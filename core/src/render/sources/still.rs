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
    use crate::color::still::oriented;
    let pixels = origin.still(&source.location, (source.width, source.height))?;
    let (pixels, width, height) =
        oriented(&pixels, source.width, source.height, report.orientation).unwrap_or((
            pixels,
            source.width,
            source.height,
        ));
    frame_from_srgb_argb(width, height, &pixels)
}

#[cfg(any(target_os = "android", test))]
fn frame_from_srgb_argb(
    width: usize,
    height: usize,
    pixels: &[i32],
) -> Result<crate::compositor::Frame, String> {
    use crate::compositor::Gamut;
    crate::render::software::frame_from_argb(width, height, pixels)
        .map(|frame| frame.as_still(Gamut::Rec709))
        .ok_or_else(|| "Invalid still image pixels".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::rec709::srgb_eotf;
    use crate::color::still::{Format, IccKind, StillReport, StillSpace, interpret};
    use crate::compositor::Gamut;

    #[test]
    fn android_argb_pixels_keep_the_srgb_reference_after_p3_source_inspection() {
        let report = StillReport {
            format: Format::Jpeg,
            icc: IccKind::DisplayP3,
            signal: None,
            orientation: 1,
            gain_map: false,
            dynamic_metadata: false,
            hdr_unscanned: false,
            alpha: false,
        };
        assert_eq!(interpret(&report).space, StillSpace::DisplayP3);

        let frame = frame_from_srgb_argb(1, 1, &[0xff80_8080_u32.cast_signed()])
            .expect("valid sRGB bitmap pixel");
        assert_eq!(frame.still_gamut(), Some(Gamut::Rec709));
        let red = f64::from(frame.pixel(0, 0)[0]);
        assert!((srgb_eotf(red) - 0.215_860_5).abs() < 1e-6);
    }
}
