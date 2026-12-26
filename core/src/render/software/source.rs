use crate::compositor::Frame;
use crate::model::{Media, Us};
use crate::render::Lut3d;

pub trait FrameSource {
    fn frame(&self, media: &Media, source_time_us: Us) -> Result<Frame, String>;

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
