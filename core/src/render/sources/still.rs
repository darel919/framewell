use super::Stream;
use crate::model::Us;
use crate::trace;

pub struct Still {
    media_id: String,
    pixels: Vec<i32>,
}

impl Still {
    pub fn new(media_id: &str, pixels: Vec<i32>) -> Self {
        trace::cpu_copy("still-decode", media_id, pixels.len() * 4);
        Self {
            media_id: media_id.to_owned(),
            pixels,
        }
    }
}

impl Stream for Still {
    fn argb(
        &mut self,
        _time_us: Us,
        _size: (usize, usize),
        _reversed: bool,
    ) -> Result<Vec<i32>, String> {
        trace::cpu_copy("still-reuse", &self.media_id, self.pixels.len() * 4);
        Ok(self.pixels.clone())
    }
}

#[cfg(target_os = "android")]
pub(crate) fn report(
    origin: &dyn super::Origin,
    location: &str,
) -> crate::color::still::StillReport {
    crate::color::still::inspect(&origin.still_head(location).unwrap_or_default())
}

#[cfg(target_os = "android")]
pub(crate) fn decode(
    origin: &dyn super::Origin,
    source: &crate::render::software::plan::SourceNeed,
    report: &crate::color::still::StillReport,
) -> Result<crate::compositor::Frame, String> {
    use crate::color::still::{StillSpace, interpret, oriented};
    use crate::compositor::Gamut;
    let pixels = origin.still(&source.location, (source.width, source.height))?;
    let (pixels, width, height) =
        oriented(&pixels, source.width, source.height, report.orientation).unwrap_or((
            pixels,
            source.width,
            source.height,
        ));
    let gamut = match interpret(report).space {
        StillSpace::Srgb => Gamut::Rec709,
        StillSpace::DisplayP3 => Gamut::DisplayP3,
    };
    crate::render::software::frame_from_argb(width, height, &pixels)
        .map(|frame| frame.as_still(gamut))
        .ok_or_else(|| "Invalid still image pixels".into())
}
