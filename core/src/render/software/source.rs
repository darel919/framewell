use crate::compositor::Frame;
use crate::model::{Clip, ColourSignal, Media, Us};
use crate::render::Lut3d;

pub(crate) type SourceFrame = (String, Us, bool, ColourSignal, Frame);

pub trait FrameSource {
    fn frame(&self, media: &Media, source_time_us: Us) -> Result<Frame, String>;

    fn interpreted_frame(
        &self,
        media: &Media,
        clip: &Clip,
        source_us: Us,
    ) -> Result<Frame, String> {
        if clip.reversed {
            self.reversed_frame(media, source_us)
        } else {
            self.frame(media, source_us)
        }
    }

    fn reversed_frame(&self, _media: &Media, _source_us: Us) -> Result<Frame, String> {
        Err("This frame source cannot decode reverse video.".to_owned())
    }

    fn text(
        &self,
        _style: &crate::model::TextStyle,
        _size: (usize, usize),
        _scale: f32,
    ) -> Result<Option<Frame>, String> {
        Ok(None)
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String>;
}
