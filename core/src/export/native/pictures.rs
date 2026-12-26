use super::Host;
use crate::color::hdr::Hdr;
use crate::compositor::Frame;
use crate::media::ndk::video::Decoder;
use crate::model::{Media, MediaKind, Us};
use crate::render::gles::FramePlan;
use crate::render::software::plan::need;
use crate::render::software::{FrameSource, frame_from_argb};
use crate::render::sources::Sources;
use crate::render::{Lut3d, parse_cube};
use std::cell::RefCell;
use std::collections::HashMap;

pub struct Pictures<'a> {
    host: &'a dyn Host,
    ten_bit: bool,
    size: (usize, usize),
    sources: RefCell<Sources>,
    decoders: RefCell<HashMap<String, (Decoder, bool)>>,
}

impl<'a> Pictures<'a> {
    pub fn new(host: &'a dyn Host, ten_bit: bool, size: (usize, usize)) -> Self {
        Self {
            host,
            ten_bit,
            size,
            sources: RefCell::default(),
            decoders: RefCell::default(),
        }
    }

    pub fn inputs(&self, plan: &FramePlan) -> Result<Vec<i32>, String> {
        self.sources.borrow_mut().pixels(self.host, plan.sources())
    }

    fn decode(&self, uri: &str, time: Us, source: Option<Hdr>) -> Result<Frame, String> {
        let mut decoders = self.decoders.borrow_mut();
        if decoders
            .get(uri)
            .is_none_or(|(decoder, _)| decoder.needs_seek(time))
        {
            decoders.remove(uri);
            let ten_bit = self.ten_bit || source.is_some();
            let tone_map = source.filter(|_| !self.ten_bit);
            let decoder = Decoder::open(self.host.open(uri)?, time, ten_bit)?.tone_mapped(tone_map);
            decoders.insert(uri.to_owned(), (decoder, true));
        }
        let (decoder, used) = decoders.get_mut(uri).ok_or("Video decoder is closed")?;
        *used = true;
        decoder.picture(time, None)
    }

    pub fn finish_frame(&self) {
        self.decoders
            .borrow_mut()
            .retain(|_, (_, used)| std::mem::take(used));
    }
}

impl FrameSource for Pictures<'_> {
    fn frame(&self, media: &Media, source_time_us: Us) -> Result<Frame, String> {
        if media.kind != MediaKind::Image {
            return self.decode(&media.uri, source_time_us, Hdr::of(media.colour));
        }
        let source = need(media, source_time_us, self.size, false);
        let pixels = self.sources.borrow_mut().pixels(self.host, [&source])?;
        frame_from_argb(source.width, source.height, &pixels)
            .ok_or_else(|| "Invalid still image pixels".into())
    }

    fn text(
        &self,
        style: &crate::model::TextStyle,
        size: (usize, usize),
        scale: f32,
    ) -> Result<Option<Frame>, String> {
        let pixels = self.host.text(style, size, scale)?;
        let text = frame_from_argb(size.0, size.1, &pixels).ok_or("Invalid text overlay pixels")?;
        Ok(Some(text))
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        parse_cube(&text).map_err(|e| e.to_string())
    }
}
