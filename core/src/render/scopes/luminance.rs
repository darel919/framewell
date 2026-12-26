use super::signal::Signal;
use crate::color::reference::{SignalMatrix, hlg_eotf, hlg_ootf, linear_luminance, pq_eotf};

const HLG_PEAK_NITS: f64 = 1_000.0;
const HLG_SYSTEM_GAMMA: f64 = 1.2;

pub fn absolute_nits(rgb_code: [f64; 3], signal: Signal) -> Option<f64> {
    let linear = match signal {
        Signal::Sdr => return None,
        Signal::Pq => rgb_code.map(pq_eotf),
        Signal::Hlg => hlg_ootf(rgb_code.map(hlg_eotf), HLG_PEAK_NITS, HLG_SYSTEM_GAMMA),
    };
    Some(linear_luminance(linear, SignalMatrix::Bt2020Ncl))
}
