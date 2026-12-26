use super::Host;
use crate::color::hdr::Hdr;
use crate::color::still::StillReport;
use crate::compositor::Frame;
use crate::media::ndk::video::Decoder;
use crate::model::{Media, MediaKind, Us};
use crate::render::gles::FramePlan;
use crate::render::software::plan::need;
use crate::render::software::{FrameSource, frame_from_argb};
use crate::render::sources::{Sources, still};
use crate::render::{Lut3d, parse_cube};
use std::cell::RefCell;
use std::collections::HashMap;

pub struct Pictures<'a> {
    host: &'a dyn Host,
    ten_bit: bool,
    managed: bool,
    size: (usize, usize),
    sources: RefCell<Sources>,
    decoders: RefCell<HashMap<String, (Decoder, bool)>>,
    stills: RefCell<HashMap<String, StillReport>>,
}

impl<'a> Pictures<'a> {
    pub fn new(host: &'a dyn Host, ten_bit: bool, managed: bool, size: (usize, usize)) -> Self {
        Self {
            host,
            ten_bit,
            managed,
            size,
            sources: RefCell::default(),
            decoders: RefCell::default(),
            stills: RefCell::default(),
        }
    }

    pub fn inputs(&self, plan: &FramePlan) -> Result<Vec<i32>, String> {
        self.sources.borrow_mut().pixels(self.host, plan.sources())
    }

    pub fn managed_inputs(&self, plan: &FramePlan) -> Result<Vec<Frame>, String> {
        self.sources.borrow_mut().frames(self.host, plan.sources())
    }

    fn decode(&self, uri: &str, time: Us, source: Option<Hdr>) -> Result<Frame, String> {
        let mut decoders = self.decoders.borrow_mut();
        if decoders
            .get(uri)
            .is_none_or(|(decoder, _)| decoder.needs_seek(time))
        {
            decoders.remove(uri);
            let file = self.host.open(uri)?;
            let decoder = if self.managed {
                Decoder::open_managed(file, time, source)
            } else {
                Decoder::open(file, time, self.ten_bit || source.is_some())
            }
            .map_err(|reason| format!("{uri}: {reason}"))?;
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
        still::decode(self.host, &source, &self.still_report(&media.uri))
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
        crate::color::lut::check_record(path, &text).map_err(str::to_owned)?;
        parse_cube(&text).map_err(|e| e.to_string())
    }
}

impl Pictures<'_> {
    fn still_report(&self, uri: &str) -> StillReport {
        let mut stills = self.stills.borrow_mut();
        stills
            .entry(uri.to_owned())
            .or_insert_with(|| still::report(self.host, uri))
            .clone()
    }
}
