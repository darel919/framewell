use crate::trace;

#[cfg(not(target_os = "android"))]
pub struct Still {
    media_id: String,
    pixels: Vec<i32>,
}

#[cfg(not(target_os = "android"))]
impl Still {
    pub fn new(media_id: &str, pixels: Vec<i32>) -> Self {
        trace::cpu_copy("still-decode", media_id, pixels.len().saturating_mul(4));
        Self {
            media_id: media_id.to_owned(),
            pixels,
        }
    }
}

#[cfg(not(target_os = "android"))]
impl super::Stream for Still {
    fn argb(
        &mut self,
        _time_us: crate::model::Us,
        _size: (usize, usize),
        _reversed: bool,
    ) -> Result<Vec<i32>, String> {
        trace::cpu_copy(
            "still-reuse",
            &self.media_id,
            self.pixels.len().saturating_mul(4),
        );
        Ok(self.pixels.clone())
    }
}

#[cfg(target_os = "android")]
pub(crate) fn report(
    origin: &dyn super::Origin,
    location: &str,
) -> crate::color::still::StillReport {
    match origin.still_head(location) {
        Ok(head) => crate::color::still::inspect(&head),
        Err(_) => crate::color::still::inspect(&[]),
    }
}

#[cfg(target_os = "android")]
pub(crate) fn decode(
    origin: &dyn super::Origin,
    source: &crate::render::software::plan::SourceNeed,
    report: &crate::color::still::StillReport,
) -> Result<crate::compositor::Frame, String> {
    use crate::color::still::{interpret, oriented};
    let interpretation = interpret(report);
    let space = interpretation
        .space
        .ok_or_else(|| "Still colour profile metadata is incomplete".to_owned())?;
    let pixels = origin.still_rgba_f16(
        &source.location,
        (source.width, source.height),
        space,
        interpretation.base_layer,
    )?;
    trace::cpu_copy(
        "still-decode",
        &source.media_id,
        pixels.len().saturating_mul(2),
    );
    let pixel_count = source
        .width
        .checked_mul(source.height)
        .ok_or_else(|| "Invalid still image dimensions".to_owned())?;
    let sample_count = pixel_count
        .checked_mul(4)
        .ok_or_else(|| "Invalid still image dimensions".to_owned())?;
    if pixels.len() != sample_count {
        return Err("Invalid still image pixels".into());
    }
    let samples = pixels
        .chunks_exact(4)
        .map(|rgba| {
            [
                rgba[0] as u16,
                rgba[1] as u16,
                rgba[2] as u16,
                rgba[3] as u16,
            ]
        })
        .collect::<Vec<_>>();
    let (samples, width, height) =
        oriented(&samples, source.width, source.height, report.orientation)
            .ok_or_else(|| "Invalid still image orientation".to_owned())?;
    frame_from_rgba_f16(width, height, &samples, space)
}

#[cfg(any(target_os = "android", test))]
fn frame_from_rgba_f16(
    width: usize,
    height: usize,
    samples: &[[u16; 4]],
    space: crate::color::still::StillSpace,
) -> Result<crate::compositor::Frame, String> {
    use crate::compositor::{Frame, Gamut};
    let count = width
        .checked_mul(height)
        .ok_or_else(|| "Invalid still image dimensions".to_owned())?;
    if count == 0 || samples.len() != count {
        return Err("Invalid still image pixels".into());
    }
    let mut pixels = Vec::with_capacity(count);
    for sample in samples {
        let [red, green, blue, alpha] = sample.map(f16_to_f32);
        if !red.is_finite() || !green.is_finite() || !blue.is_finite() || !alpha.is_finite() {
            return Err("Still image contains a non-finite pixel".into());
        }
        if !(0.0..=1.0).contains(&alpha) {
            return Err("Still image alpha is outside its supported range".into());
        }
        let inverse_alpha = if alpha > 0.0 { alpha.recip() } else { 0.0 };
        pixels.push([
            red * inverse_alpha,
            green * inverse_alpha,
            blue * inverse_alpha,
            alpha,
        ]);
    }
    let gamut = match space {
        crate::color::still::StillSpace::Srgb => Gamut::Rec709,
        crate::color::still::StillSpace::DisplayP3 => Gamut::DisplayP3,
    };
    Frame::new(width, height, pixels)
        .map(|frame| frame.as_still(gamut))
        .ok_or_else(|| "Invalid still image pixels".into())
}

#[cfg(any(target_os = "android", test))]
fn f16_to_f32(value: u16) -> f32 {
    let sign = u32::from(value & 0x8000) << 16;
    let exponent = u32::from((value >> 10) & 0x1f);
    let fraction = u32::from(value & 0x03ff);
    let bits = match exponent {
        0 if fraction == 0 => sign,
        0 => {
            let shift = fraction.leading_zeros() - 21;
            let normalized = fraction << shift;
            sign | ((113 - shift) << 23) | ((normalized & 0x03ff) << 13)
        }
        0x1f => sign | 0x7f80_0000 | (fraction << 13),
        _ => sign | ((exponent + 112) << 23) | (fraction << 13),
    };
    f32::from_bits(bits)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::still::{Format, IccKind, StillReport, interpret};

    #[test]
    fn display_p3_f16_still_matches_the_shared_mastering_reference_pixel() {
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
        let interpretation = interpret(&report);
        let frame = frame_from_rgba_f16(
            1,
            1,
            &[[0x3c00, 0x0000, 0x0000, 0x3c00]],
            interpretation.space.expect("known still space"),
        )
        .expect("valid Display P3 F16 pixel");
        assert_eq!(
            frame.still_gamut(),
            Some(crate::compositor::Gamut::DisplayP3)
        );

        let clip = crate::model::Clip::default();
        let layer = crate::compositor::Layer {
            source: &frame,
            clip: &clip,
            lut: None,
            transition: None,
        };
        let output = crate::compositor::Output {
            width: 1,
            height: 1,
            time_us: 0,
            domain: crate::compositor::Domain::Mastered(crate::color::master::Master::Pq),
            graphics_white_nits: crate::model::DEFAULT_GRAPHICS_WHITE_NITS,
        };
        let grain = crate::render::grain::GrainAtlas::generate();
        let pixel = crate::compositor::compose(&[layer], output, &grain).pixel(0, 0);
        let reference = [0.153_02, 0.009_28, -0.000_24];
        for (actual, expected) in pixel[..3].iter().zip(reference) {
            assert!((f64::from(*actual) - expected).abs() < 4e-4);
        }
        assert_eq!(pixel[3], 1.0);
    }
}
