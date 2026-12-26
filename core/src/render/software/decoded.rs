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

pub struct Decoded {
    frames: Vec<(String, Us, Frame)>,
}

impl Decoded {
    pub fn new(frames: Vec<(String, Us, Frame)>) -> Self {
        Self { frames }
    }
}

impl FrameSource for Decoded {
    fn frame(&self, media: &Media, source_time_us: Us) -> Result<Frame, String> {
        self.frames
            .iter()
            .find(|(id, time, _)| *id == media.id && *time == source_time_us)
            .map(|(_, _, frame)| frame.clone())
            .ok_or_else(|| format!("no decoded frame for {} at {source_time_us} us", media.id))
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String> {
        load_lut(path)
    }
}
