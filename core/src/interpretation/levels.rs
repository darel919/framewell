use crate::model::ColourSignal;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SampleEncoding {
    Rgb,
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
    if !(8..=16).contains(&bit_depth) || !samples.iter().all(|sample| sample.is_finite()) {
        return None;
    }
    let [a, b, c] = samples;
    let scale = f32::from(1u16 << (bit_depth - 8));
    let max = f32::from(u16::MAX >> (16 - bit_depth));
    let center = 128.0 * scale;
    Some(match encoding {
        SampleEncoding::Rgb => [a / max, b / max, c / max],
        SampleEncoding::FullYcbcr => [a / max, (b - center) / max, (c - center) / max],
        SampleEncoding::LimitedYcbcr => [
            (a - 16.0 * scale) / (219.0 * scale),
            (b - center) / (224.0 * scale),
            (c - center) / (224.0 * scale),
        ],
    })
}
