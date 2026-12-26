use super::codec::{Codec, Output};
use super::extractor::Extractor;
use super::ffi::BUFFER_FLAG_END_OF_STREAM;
use super::format::Key;
use super::pcm::feed;
use super::yuv::Layout;
use crate::compositor::Frame;
use crate::export::route::{P010, SEMIPLANAR};
use crate::media::source::depth::probe;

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
    current: Option<Picture>,
    next: Option<Picture>,
}

struct Picture {
    time: i64,
    layout: Layout,
    bytes: Vec<u8>,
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
            current: None,
            next: None,
        })
    }

    pub fn needs_seek(&self, time: i64) -> bool {
        self.current.as_ref().is_some_and(|p| p.time > time)
    }

    pub fn picture(&mut self, time: i64, size: Option<(usize, usize)>) -> Result<Frame, String> {
        if self.current.is_none() {
            self.current = self.read()?;
        }
        while self.current.as_ref().is_some_and(|p| p.time < time) {
            if self.next.is_none() {
                self.next = self.read()?;
            }
            if self.next.as_ref().is_none_or(|p| p.time > time) {
                break;
            }
            self.current = self.next.take();
        }
        let frame = self
            .current
            .as_ref()
            .ok_or("The video decoder produced no picture")?;
        frame.layout.decode(&frame.bytes, size)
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

    fn read(&mut self) -> Result<Option<Picture>, String> {
        let mut pending = 0;
        while !self.output_done {
            if !self.input_done {
                feed(&self.codec, &self.extractor, &mut self.input_done)?;
            }
            match self.codec.dequeue_output(10_000) {
                Output::Pending if pending >= 500 => return Err("Video decoder stalled".into()),
                Output::Pending => pending += 1,
                Output::FormatChanged => {
                    self.layout = Some(self.output_layout()?);
                }
                Output::Buffer { index, info } => {
                    self.output_done = info.flags & BUFFER_FLAG_END_OF_STREAM != 0;
                    let bytes = (info.size > 0).then(|| {
                        self.codec
                            .with_output(index, info.offset, info.size, <[u8]>::to_vec)
                    });
                    self.codec.release_output(index)?;
                    if let Some(bytes) = bytes {
                        return Ok(Some(Picture {
                            time: info.presentation_time_us,
                            layout: self.layout.ok_or("Video arrived before its format")?,
                            bytes: bytes?,
                        }));
                    }
                }
            }
        }
        Ok(None)
    }
}
