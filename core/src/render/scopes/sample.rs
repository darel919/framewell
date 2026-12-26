use super::bins::{Reading, bin_of};
use super::luminance::absolute_nits;
use super::signal::Signal;
use crate::color::reference::{encoded_ycbcr, pq_oetf};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    pub luma: Reading,
    pub rgb: [Reading; 3],
    pub chroma: [usize; 2],
    pub nits: Option<Reading>,
}

pub fn sample(rgb: [f32; 3], signal: Signal) -> Option<Sample> {
    let rgb = rgb.map(f64::from);
    let [luma, cb, cr] = encoded_ycbcr(rgb, signal.matrix());
    let invalid =
        rgb.iter().any(|value| value.is_nan()) || [luma, cb, cr].iter().any(|value| value.is_nan());
    if invalid {
        return None;
    }
    Some(Sample {
        luma: Reading::of(luma),
        rgb: rgb.map(Reading::of),
        chroma: [cb, cr].map(|value| bin_of(value + 0.5)),
        nits: absolute_nits(rgb, signal).map(|nits| Reading::of(pq_oetf(nits))),
    })
}
