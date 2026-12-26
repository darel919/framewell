use super::source::FrameSource;
use crate::compositor::Frame;
use crate::model::{Media, Us};
use crate::render::{Lut3d, parse_cube};
use std::cell::RefCell;
use std::time::SystemTime;

struct CachedLut {
    path: String,
    modified: Option<SystemTime>,
    lut: Lut3d,
}

thread_local! {
    static LAST_LUT: RefCell<Option<CachedLut>> = const { RefCell::new(None) };
}

fn load_lut(path: &str) -> Result<Lut3d, String> {
    let modified = std::fs::metadata(path)
        .and_then(|data| data.modified())
        .ok();
    LAST_LUT.with_borrow_mut(|slot| {
        if let Some(cached) = slot
            && cached.path == path
            && cached.modified == modified
        {
            return Ok(cached.lut.clone());
        }
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("cannot read the LUT {path}: {error}"))?;
        let lut = parse_cube(&text).map_err(|error| error.to_string())?;
        *slot = Some(CachedLut {
            path: path.to_owned(),
            modified,
            lut: lut.clone(),
        });
        Ok(lut)
    })
}

pub(super) type TextRaster<'a> =
    dyn Fn(&crate::model::TextStyle, (usize, usize), f32) -> Result<Vec<i32>, String> + 'a;

pub(super) struct Decoded<'a> {
    pub(super) frames: Vec<(String, Us, Frame)>,
    pub(super) text: Option<&'a TextRaster<'a>>,
}

impl Decoded<'_> {
    pub fn new(frames: Vec<(String, Us, Frame)>) -> Self {
        Self { frames, text: None }
    }
}

impl FrameSource for Decoded<'_> {
    fn frame(&self, media: &Media, source_time_us: Us) -> Result<Frame, String> {
        self.frames
            .iter()
            .find(|(id, time, _)| *id == media.id && *time == source_time_us)
            .map(|(_, _, frame)| frame.clone())
            .ok_or_else(|| format!("no decoded frame for {} at {source_time_us} us", media.id))
    }

    fn text(
        &self,
        style: &crate::model::TextStyle,
        size: (usize, usize),
        scale: f32,
    ) -> Result<Option<Frame>, String> {
        let Some(raster) = self.text else {
            return Ok(None);
        };
        let pixels = raster(style, size, scale)?;
        super::frame_from_argb(size.0, size.1, &pixels)
            .map(Some)
            .ok_or_else(|| "Invalid preview text pixels".into())
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String> {
        load_lut(path)
    }
}
