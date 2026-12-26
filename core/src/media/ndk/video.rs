use super::codec::{Codec, Output};
use super::extractor::Extractor;
use super::ffi::BUFFER_FLAG_END_OF_STREAM;
use super::format::Key;
use super::pcm::feed;
use super::yuv::Layout;
use crate::color::hdr::{Hdr, to_rec709};
use crate::compositor::Frame;
use crate::export::route::{P010, SEMIPLANAR};
use crate::media::source::depth::probe;
use crate::model::{ColourStandard, ColourTags, ColourTransfer, Us};
use crate::render::software::argb_from_frame;
use crate::render::sources::Stream;
use crate::trace;
use std::collections::VecDeque;

const QUEUE_DEPTH: usize = 3;
const FEED_BURST: usize = 4;
const WAIT_US: i64 = 10_000;
const STALL_LIMIT: u32 = 500;
const FORWARD_SEEK_US: i64 = 1_000_000;
const ROUNDING_US: i64 = 1_000;
const SDR: ColourTags = ColourTags {
    standard: ColourStandard::Bt709,
    transfer: ColourTransfer::Sdr,
};

pub struct Decoder {
    extractor: Extractor,
    codec: Codec,
    rotation: i32,
    standard: Option<i32>,
    range: Option<i32>,
    requested: i32,
    layout: Option<Layout>,
    input_done: bool,
    output_done: bool,
    consumed: bool,
    queue: VecDeque<Picture>,
    behind: Option<Picture>,
    tone_map: Option<Hdr>,
}

struct Picture {
    time: i64,
    layout: Layout,
    bytes: Vec<u8>,
}

enum Poll {
    Waiting,
    Progress,
    Ready(Picture),
}

impl Decoder {
    pub fn open(file: (i32, i64, i64), start: i64, ten_bit: bool) -> Result<Self, String> {
        let extractor = Extractor::open(file.0, file.1, file.2)?;
        let mut format = extractor.select("video/")?;
        if start > 0 {
            extractor.seek_previous_sync(start)?;
        }
        let mime = format.get_string(Key::Mime).ok_or("Missing video MIME")?;
        let depth = probe(
            &mime,
            format.get_i32(Key::Profile),
            &format.config(c"csd-0"),
        );
        let requested = if ten_bit && depth != Some(8) {
            P010
        } else {
            SEMIPLANAR
        };
        let rotation = format
            .get_i32(Key::Rotation)
            .unwrap_or_default()
            .rem_euclid(360);
        format.set_i32(Key::Rotation, 0);
        format.set(c"color-format", requested);
        let mut codec = Codec::decoder(&mime)?;
        codec.configure(&format)?;
        codec.start()?;
        Ok(Self {
            extractor,
            codec,
            rotation,
            requested,
            standard: format.get_i32(Key::ColorStandard),
            range: format.get_i32(Key::ColorRange),
            layout: None,
            input_done: false,
            output_done: false,
            consumed: false,
            queue: VecDeque::with_capacity(QUEUE_DEPTH),
            behind: None,
            tone_map: None,
        })
    }

    pub fn tone_mapped(mut self, hdr: Option<Hdr>) -> Self {
        self.tone_map = hdr;
        self
    }

    pub fn needs_seek(&self, time: i64) -> bool {
        let target = time.saturating_add(ROUNDING_US);
        let passed = self.queue.front().is_some_and(|p| p.time > target);
        self.consumed && passed && self.behind_for(time).is_none()
    }

    fn behind_for(&self, time: i64) -> Option<&Picture> {
        let target = time.saturating_add(ROUNDING_US);
        let front = self.queue.front()?;
        self.behind
            .as_ref()
            .filter(|p| p.time <= target && front.time > target)
    }

    pub fn picture(&mut self, time: i64, size: Option<(usize, usize)>) -> Result<Frame, String> {
        let frame = self.decoded(time, size)?;
        Ok(match self.tone_map {
            Some(hdr) => frame.converted(Some(SDR), |rgb| to_rec709(hdr, rgb)),
            None => frame,
        })
    }

    fn decoded(&mut self, time: i64, size: Option<(usize, usize)>) -> Result<Frame, String> {
        if self.needs_seek(time) || self.far_ahead(time) {
            self.seek(time)?;
        }
        if let Some(previous) = self.behind_for(time) {
            return previous.layout.decode(&previous.bytes, size);
        }
        self.advance(time)?;
        let picture = self
            .queue
            .front()
            .ok_or("The video decoder produced no picture")?;
        let frame = picture.layout.decode(&picture.bytes, size)?;
        self.prefetch()?;
        Ok(frame)
    }

    fn far_ahead(&self, time: i64) -> bool {
        !self.output_done
            && self
                .queue
                .back()
                .is_some_and(|p| time.saturating_sub(p.time) > FORWARD_SEEK_US)
    }

    fn seek(&mut self, time: i64) -> Result<(), String> {
        self.codec.flush()?;
        self.extractor.seek_previous_sync(time.max(0))?;
        self.queue.clear();
        self.behind = None;
        self.input_done = false;
        self.output_done = false;
        self.consumed = false;
        Ok(())
    }

    fn advance(&mut self, time: i64) -> Result<(), String> {
        let target = time.saturating_add(ROUNDING_US);
        if self.queue.is_empty() && !self.fill()? {
            return Ok(());
        }
        while self.queue.front().is_some_and(|p| p.time < target) {
            if self.queue.len() < 2 && !self.fill()? {
                break;
            }
            if self.queue.get(1).is_none_or(|p| p.time > target) {
                break;
            }
            self.behind = self.queue.pop_front();
            self.consumed = true;
        }
        Ok(())
    }

    fn fill(&mut self) -> Result<bool, String> {
        let Some(picture) = self.read()? else {
            return Ok(false);
        };
        self.queue.push_back(picture);
        Ok(true)
    }

    fn prefetch(&mut self) -> Result<(), String> {
        while self.queue.len() < QUEUE_DEPTH && !self.output_done {
            self.feed_inputs(FEED_BURST, 0)?;
            match self.poll(0)? {
                Poll::Ready(picture) => self.queue.push_back(picture),
                Poll::Progress => {}
                Poll::Waiting => break,
            }
        }
        Ok(())
    }

    fn output_layout(&self) -> Result<Layout, String> {
        let mut format = self.codec.output_format()?;
        for (key, value) in [
            (Key::ColorStandard, self.standard),
            (Key::ColorRange, self.range),
        ] {
            if let Some(value) = value.filter(|_| format.get_i32(key).is_none()) {
                format.set_i32(key, value);
            }
        }
        Layout::read(&format, self.rotation, self.requested)
    }

    fn feed_inputs(&mut self, burst: usize, timeout_us: i64) -> Result<(), String> {
        for _ in 0..burst {
            if self.input_done {
                break;
            }
            feed(
                &self.codec,
                &self.extractor,
                &mut self.input_done,
                timeout_us,
            )?;
        }
        Ok(())
    }

    fn read(&mut self) -> Result<Option<Picture>, String> {
        let mut waiting = 0;
        while !self.output_done {
            self.feed_inputs(1, WAIT_US)?;
            match self.poll(WAIT_US)? {
                Poll::Ready(picture) => return Ok(Some(picture)),
                Poll::Waiting if waiting >= STALL_LIMIT => {
                    return Err("Video decoder stalled".into());
                }
                Poll::Waiting => waiting += 1,
                Poll::Progress => {}
            }
        }
        Ok(None)
    }

    fn poll(&mut self, timeout_us: i64) -> Result<Poll, String> {
        match self.codec.dequeue_output(timeout_us) {
            Output::Pending => Ok(Poll::Waiting),
            Output::FormatChanged => {
                self.layout = Some(self.output_layout()?);
                Ok(Poll::Progress)
            }
            Output::Buffer { index, info } => {
                self.output_done = info.flags & BUFFER_FLAG_END_OF_STREAM != 0;
                let bytes = (info.size > 0).then(|| {
                    self.codec
                        .with_output(index, info.offset, info.size, <[u8]>::to_vec)
                });
                self.codec.release_output(index)?;
                let Some(bytes) = bytes else {
                    return Ok(Poll::Progress);
                };
                let bytes = bytes?;
                trace::cpu_copy(
                    "decoder-output",
                    &format!("time_us={}", info.presentation_time_us),
                    bytes.len(),
                );
                Ok(Poll::Ready(Picture {
                    time: info.presentation_time_us,
                    layout: self.layout.ok_or("Video arrived before its format")?,
                    bytes,
                }))
            }
        }
    }
}

impl Stream for Decoder {
    fn argb(&mut self, time_us: Us, size: (usize, usize)) -> Result<Vec<i32>, String> {
        let pixels = argb_from_frame(&self.picture(time_us, Some(size))?);
        trace::cpu_copy(
            "picture-to-argb",
            &format!("time_us={time_us}"),
            pixels.len() * 4,
        );
        Ok(pixels)
    }
}
