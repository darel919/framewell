use super::space::{DIFFUSE_WHITE_NITS, PEAK_NITS, SDR_WHITE_NITS};
use crate::color::gamut::{Rgb, apply, rec709_to_rec2020, rec2020_to_rec709};

pub use crate::color::transfer_constants::V2_DEFAULT_KNEE;
use crate::color::transfer_constants::{HLG_KNEE_NITS, LUMA_2020, PQ_PEAK_NITS};
pub const V2_MAX_KNEE: f64 = 0.99;

pub fn hdr_to_sdr_v2(nits: Rgb, knee: f64) -> Rgb {
    let nits = nits.map(finite_nonnegative);
    let luminance = luma_2020(nits);
    if luminance <= 0.0 {
        return [0.0; 3];
    }
    let target = SDR_WHITE_NITS * exp_shoulder(luminance / DIFFUSE_WHITE_NITS, knee, 1.0);
    let scaled = apply(
        rec2020_to_rec709(),
        nits.map(|nit| nit * target / luminance),
    );
    let fitted = fit_to_range(scaled, target, 0.0, SDR_WHITE_NITS);
    apply(rec709_to_rec2020(), fitted)
}

pub fn pq_superwhite(nits: Rgb) -> Rgb {
    shoulder_2020(nits, PEAK_NITS, PQ_PEAK_NITS)
}

pub fn hlg_superwhite(nits: Rgb) -> Rgb {
    shoulder_2020(nits, HLG_KNEE_NITS, PEAK_NITS)
}

pub fn highlight_knee(recovery: f32) -> f64 {
    let recovery = if recovery.is_finite() {
        f64::from(recovery.clamp(0.0, 1.0))
    } else {
        0.0
    };
    V2_DEFAULT_KNEE + (V2_MAX_KNEE - V2_DEFAULT_KNEE) * recovery
}

pub fn exp_shoulder(x: f64, knee: f64, asymptote: f64) -> f64 {
    if x <= knee {
        x
    } else {
        let span = asymptote - knee;
        asymptote - span * (-(x - knee) / span).exp()
    }
}

fn shoulder_2020(nits: Rgb, knee: f64, asymptote: f64) -> Rgb {
    let nits = nits.map(finite_nonnegative);
    let luminance = luma_2020(nits);
    if luminance <= 0.0 {
        return [0.0; 3];
    }
    let target = exp_shoulder(luminance, knee, asymptote);
    let scaled = nits.map(|nit| nit * target / luminance);
    fit_to_range(scaled, target, 0.0, asymptote)
}

pub fn fit_to_range(rgb: Rgb, pivot: f64, low: f64, high: f64) -> Rgb {
    let factor = rgb.iter().fold(1.0_f64, |factor, &channel| {
        factor.min(max_factor(channel, pivot, low, high))
    });
    rgb.map(|channel| (pivot + factor * (channel - pivot)).clamp(low, high))
}

fn max_factor(value: f64, pivot: f64, low: f64, high: f64) -> f64 {
    let delta = value - pivot;
    if value > high && delta > 0.0 {
        ((high - pivot) / delta).clamp(0.0, 1.0)
    } else if value < low && delta < 0.0 {
        ((pivot - low) / -delta).clamp(0.0, 1.0)
    } else {
        1.0
    }
}

pub fn luma_2020([red, green, blue]: Rgb) -> f64 {
    LUMA_2020[0] * red + LUMA_2020[1] * green + LUMA_2020[2] * blue
}

pub fn finite_nonnegative(value: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}
