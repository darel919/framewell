use crate::model::ColourSignal;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SampleEncoding {
    Rgb,
    NormalizedRgb,
    FullYcbcr,
    LimitedYcbcr,
}

impl SampleEncoding {
    pub fn of(signal: ColourSignal) -> Self {
        match (signal.matrix, signal.full_range) {
            (Some(0), _) => Self::Rgb,
            (_, Some(true)) => Self::FullYcbcr,
            _ => Self::LimitedYcbcr,
        }
    }
}

pub fn normalize_samples(
    encoding: SampleEncoding,
    bit_depth: u8,
    samples: [f32; 3],
) -> Option<[f32; 3]> {
    if !samples.iter().all(|sample| sample.is_finite()) {
        return None;
    }
    if encoding == SampleEncoding::NormalizedRgb {
        return Some(samples);
    }
    if !(8..=16).contains(&bit_depth) {
        return None;
    }
    let scale = f32::from(1u16 << (bit_depth - 8));
    let max = f32::from(u16::MAX >> (16 - bit_depth));
    let center = 128.0 * scale;
    match encoding {
        SampleEncoding::Rgb => Some(samples.map(|sample| sample / max)),
        SampleEncoding::NormalizedRgb => Some(samples),
        SampleEncoding::FullYcbcr => Some(normalize_ycbcr_codes(samples, 0.0, max, center, max)),
        SampleEncoding::LimitedYcbcr => Some(normalize_ycbcr_codes(
            samples,
            16.0 * scale,
            219.0 * scale,
            center,
            224.0 * scale,
        )),
    }
}

pub(crate) fn normalize_ycbcr_codes(
    [y, cb, cr]: [f32; 3],
    black: f32,
    luma_range: f32,
    center: f32,
    chroma_range: f32,
) -> [f32; 3] {
    [
        (y - black) / luma_range,
        (cb - center) / chroma_range,
        (cr - center) / chroma_range,
    ]
}

#[cfg(test)]
mod tests {
    use super::{SampleEncoding, normalize_samples};

    #[test]
    fn limited_and_full_ycbcr_normalize_eight_and_ten_bit_endpoints_and_excursions() {
        for (encoding, depth, black, white, center, scale) in [
            (SampleEncoding::LimitedYcbcr, 8, 16.0, 235.0, 128.0, 1.0),
            (SampleEncoding::FullYcbcr, 8, 0.0, 255.0, 128.0, 1.0),
            (SampleEncoding::LimitedYcbcr, 10, 64.0, 940.0, 512.0, 4.0),
            (SampleEncoding::FullYcbcr, 10, 0.0, 1023.0, 512.0, 4.0),
        ] {
            assert_eq!(
                normalize_samples(encoding, depth, [black, center, center]),
                Some([0.0, 0.0, 0.0])
            );
            assert_eq!(
                normalize_samples(encoding, depth, [white, center, center]),
                Some([1.0, 0.0, 0.0])
            );
            let under = normalize_samples(encoding, depth, [black - 8.0 * scale, center, center])
                .expect("finite luma excursion");
            let over = normalize_samples(encoding, depth, [white + 8.0 * scale, center, center])
                .expect("finite luma excursion");
            assert!(under[0] < 0.0);
            assert!(over[0] > 1.0);
            let chroma = if encoding == SampleEncoding::FullYcbcr {
                f32::from(u16::MAX >> (16 - depth))
            } else {
                224.0 * scale
            };
            assert_eq!(
                normalize_samples(encoding, depth, [black, center + chroma, center - chroma]),
                Some([0.0, 1.0, -1.0])
            );
        }
    }

    #[test]
    fn normalized_decoder_rgb_is_preserved_without_code_value_rescaling() {
        let decoded = [0.5, 1.25, -0.25];
        assert_eq!(
            normalize_samples(SampleEncoding::NormalizedRgb, 8, decoded),
            Some(decoded)
        );
        assert_eq!(
            normalize_samples(SampleEncoding::Rgb, 8, decoded),
            Some(decoded.map(|sample| sample / 255.0))
        );
    }
}
