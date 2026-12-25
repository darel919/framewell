use crate::compositor::Frame;
use crate::model::{Media, Us};
use crate::render::Lut3d;

pub trait FrameSource {
    fn frame(&self, media: &Media, source_time_us: Us) -> Result<Frame, String>;

    fn lut(&self, path: &str) -> Result<Lut3d, String>;
}
