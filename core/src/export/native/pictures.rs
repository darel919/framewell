use super::Host;
use crate::color::hdr::Hdr;
use crate::color::still::StillReport;
use crate::compositor::Frame;
use crate::export::image_png::{Depth, Signal};
use crate::media::ndk::video::Decoder;
use crate::model::{Clip, ColourSignal, ColourTags, Media, MediaKind, Us};
use crate::reference::timeline::source::{clip_colour, decoder_signal};
use crate::render::gles::FramePlan;
use crate::render::software::plan::need;
use crate::render::software::{FrameSource, frame_from_argb};
use crate::render::sources::{Sources, still};
use crate::render::{Lut3d, parse_cube};
use std::cell::RefCell;
use std::collections::HashMap;

type DecoderKey = (String, Option<u32>, Option<Hdr>, ColourSignal, bool);
type Decoders = HashMap<DecoderKey, (Decoder, bool)>;

pub struct Pictures<'a> {
    host: &'a dyn Host,
    ten_bit: bool,
    managed: bool,
    image: Option<(Depth, Signal)>,
    size: (usize, usize),
    sources: RefCell<Sources>,
    decoders: RefCell<Decoders>,
    stills: RefCell<HashMap<String, StillReport>>,
}

impl<'a> Pictures<'a> {
    pub fn new(host: &'a dyn Host, ten_bit: bool, managed: bool, size: (usize, usize)) -> Self {
        Self {
            host,
            ten_bit,
            managed,
            image: None,
            size,
            sources: RefCell::default(),
            decoders: RefCell::default(),
            stills: RefCell::default(),
        }
    }

    pub fn for_images(
        host: &'a dyn Host,
        size: (usize, usize),
        depth: Depth,
        signal: Signal,
    ) -> Self {
        let mut pictures = Self::new(host, depth == Depth::Sixteen, true, size);
        pictures.image = Some((depth, signal));
        pictures
    }

    pub fn inputs(&self, plan: &FramePlan) -> Result<Vec<i32>, String> {
        self.sources.borrow_mut().pixels(self.host, plan.sources())
    }

    pub fn managed_inputs(&self, plan: &FramePlan) -> Result<Vec<Frame>, String> {
        self.sources.borrow_mut().frames(self.host, plan.sources())
    }

    fn decode(
        &self,
        uri: &str,
        time: Us,
        colour: Option<ColourTags>,
        input: ColourSignal,
        reversed: bool,
        track_index: Option<u32>,
    ) -> Result<Frame, String> {
        let mut decoders = self.decoders.borrow_mut();
        let source = Hdr::of(colour);
        let key = (uri.to_owned(), track_index, source, input, reversed);
        if decoders
            .get(&key)
            .is_none_or(|(decoder, _)| !reversed && decoder.needs_seek(time))
        {
            decoders.remove(&key);
            let file = self.host.open(uri)?;
            let track_index = track_index
                .ok_or_else(|| format!("{uri} has no selected source video track"))?
                as usize;
            let decoder = if let Some((depth, signal)) = self.image {
                Decoder::open_image(file, track_index, time, source, depth, signal, input)
            } else if self.managed || reversed || input != ColourSignal::default() {
                Decoder::open_interpreted(file, track_index, time, source, input)
            } else {
                Decoder::open(file, track_index, time, self.ten_bit || source.is_some())
            }
            .map_err(|reason| format!("{uri}: {reason}"))?;
            decoders.insert(key.clone(), (decoder, true));
        }
        let (decoder, used) = decoders.get_mut(&key).ok_or("Video decoder is closed")?;
        *used = true;
        if reversed {
            decoder.reversed_picture(time, None)
        } else {
            decoder.picture(time, None)
        }
        .map(|frame| frame.with_colour(colour))
    }

    pub fn finish_frame(&self) {
        self.decoders
            .borrow_mut()
            .retain(|_, (_, used)| std::mem::take(used));
    }
}

impl FrameSource for Pictures<'_> {
    fn frame(&self, media: &Media, source_time_us: Us) -> Result<Frame, String> {
        self.interpreted_frame(media, &Clip::default(), source_time_us)
    }

    fn interpreted_frame(
        &self,
        media: &Media,
        clip: &Clip,
        source_time_us: Us,
    ) -> Result<Frame, String> {
        if media.kind != MediaKind::Image {
            return self.decode(
                &media.uri,
                source_time_us,
                clip_colour(media, clip),
                decoder_signal(media, clip),
                clip.reversed,
                media.selected_video_track_index,
            );
        }
        if self.image.is_some() {
            return Err("PNG sequence export cannot preserve imported still precision.".into());
        }
        let source = need(media, clip, source_time_us, self.size, false);
        still::decode(self.host, &source, &self.still_report(&media.uri))
    }

    fn reversed_frame(&self, media: &Media, source_time_us: Us) -> Result<Frame, String> {
        self.interpreted_frame(
            media,
            &Clip {
                reversed: true,
                ..Clip::default()
            },
            source_time_us,
        )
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
