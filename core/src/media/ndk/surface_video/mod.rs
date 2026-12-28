mod reader;
mod signal;

use super::codec::{Codec, Output};
use super::extractor::Extractor;
use super::ffi::{AMediaCodecBufferInfo, BUFFER_FLAG_END_OF_STREAM};
use super::format::{Key, MediaFormat};
use super::pcm::feed;
use crate::color::hdr::Hdr;
use crate::media::source::depth::probe;
use reader::{Image, Reader};
use std::rc::Rc;
use std::time::{Duration, Instant};

pub use signal::Signal;

const WAIT: Duration = Duration::from_millis(150);
const CODEC_CONFIG: u32 = 2;

#[derive(Clone)]
pub struct Picture {
    pub image: Rc<Image>,
    pub signal: Signal,
    time: i64,
}

pub struct Decoder {
    codec: Codec,
    reader: Rc<Reader>,
    extractor: Extractor,
    track: MediaFormat,
    depth: u8,
    hdr: Option<Hdr>,
    rotation: i32,
    signal: Option<Signal>,
    input_done: bool,
    output_done: bool,
    held: Option<(usize, AMediaCodecBufferInfo)>,
    current: Option<Picture>,
    last_request: i64,
}

impl Decoder {
    pub fn open(
        file: (i32, i64, i64),
        track_index: usize,
        start: i64,
        hdr: Option<Hdr>,
    ) -> Result<Self, String> {
        let extractor = Extractor::open(file.0, file.1, file.2)?;
        let mut track = extractor.select_video(track_index)?;
        let mime = track.get_string(Key::Mime).ok_or("Missing video MIME")?;
        let depth = probe(&mime, track.get_i32(Key::Profile), &track.config(c"csd-0"))
            .filter(|depth| matches!(depth, 8 | 10))
            .ok_or("GPU decode requires a confirmed 8-bit or 10-bit source")?;
        let rotation = track
            .get_i32(Key::Rotation)
            .unwrap_or_default()
            .rem_euclid(360);
        Signal::read(&track, &track, depth, hdr, rotation)?;
        let width = track.get_i32(Key::Width).ok_or("Missing track width")?;
        let height = track.get_i32(Key::Height).ok_or("Missing track height")?;
        if start > 0 {
            extractor.seek_previous_sync(start)?;
        }
        track.set_i32(Key::Rotation, 0);
        let reader = Reader::open(width, height)?;
        let mut codec = Codec::decoder(&mime)?;
        codec.configure_window(&track, reader.window()?)?;
        codec.start()?;
        Ok(Self {
            codec,
            reader,
            extractor,
            track,
            depth,
            hdr,
            rotation,
            signal: None,
            input_done: false,
            output_done: false,
            held: None,
            current: None,
            last_request: start,
        })
    }

    pub fn needs_reopen(&self, time: i64) -> bool {
        self.current.as_ref().is_some_and(|current| {
            let delta = time.saturating_sub(current.time);
            delta > 1_000_000 || time < self.last_request && delta < -1_000
        })
    }

    pub fn picture(&mut self, time: i64) -> Result<Picture, String> {
        let deadline = Instant::now() + WAIT;
        let target = time.saturating_add(1_000);
        while Instant::now() < deadline {
            if let Some((index, info)) = self.held.take() {
                if info.presentation_time_us > target && self.current.is_some() {
                    self.held = Some((index, info));
                    break;
                }
                self.current = Some(self.acquire(index, &info, deadline)?);
                if self
                    .current
                    .as_ref()
                    .is_some_and(|picture| picture.time >= target)
                {
                    break;
                }
            } else if self.output_done {
                break;
            } else {
                self.dequeue()?;
            }
        }
        if Instant::now() >= deadline {
            return Err("GPU decoder did not reach the requested frame in time".into());
        }
        self.last_request = time;
        self.current
            .clone()
            .ok_or_else(|| "GPU decoder produced no picture".into())
    }

    fn dequeue(&mut self) -> Result<(), String> {
        if !self.input_done {
            feed(&self.codec, &self.extractor, &mut self.input_done, 0)?;
        }
        match self.codec.dequeue_output(1_000) {
            Output::Pending => {}
            Output::FormatChanged => {
                let output = self.codec.output_format()?;
                self.signal = Some(Signal::read(
                    &output,
                    &self.track,
                    self.depth,
                    self.hdr,
                    self.rotation,
                )?);
            }
            Output::Buffer { index, info } => {
                self.output_done = info.flags & BUFFER_FLAG_END_OF_STREAM != 0;
                if info.flags & CODEC_CONFIG != 0 || self.output_done && info.size == 0 {
                    self.codec.release_output(index)?;
                } else {
                    self.held = Some((index, info));
                }
            }
        }
        Ok(())
    }

    fn acquire(
        &self,
        index: usize,
        info: &AMediaCodecBufferInfo,
        deadline: Instant,
    ) -> Result<Picture, String> {
        let signal = self
            .signal
            .ok_or("GPU decoder output arrived before its format")?;
        let timestamp = info
            .presentation_time_us
            .checked_mul(1_000)
            .filter(|timestamp| *timestamp >= 0)
            .ok_or("Invalid GPU decoder timestamp")?;
        self.codec.render_output(index, timestamp)?;
        let image = self.reader.acquire(deadline, timestamp)?;
        if image.crop()? != signal.crop {
            return Err("ImageReader crop differs from decoder output".into());
        }
        Ok(Picture {
            image: Rc::new(image),
            signal,
            time: info.presentation_time_us,
        })
    }
}
