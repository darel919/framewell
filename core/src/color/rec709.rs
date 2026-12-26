use super::gamut::{Rgb, ap0_to_rec709, apply};

use super::transfer_constants::{
    LINEAR_SEGMENT_END, LINEAR_SLOPE, OFFSET, POWER, SCALE, SRGB_OFFSET, SRGB_POWER, SRGB_SCALE,
    SRGB_SLOPE, SRGB_THRESHOLD,
};

pub const SHOULDER_START: f64 = 0.8;

pub fn roll_off(linear: f64) -> f64 {
    if linear <= SHOULDER_START {
        linear
    } else {
        let excess = (linear - SHOULDER_START) / (1.0 - SHOULDER_START);
        SHOULDER_START + (1.0 - SHOULDER_START) * (1.0 - 1.0 / (1.0 + excess))
    }
}

pub fn oetf(linear: f64) -> f64 {
    if linear < LINEAR_SEGMENT_END {
        LINEAR_SLOPE * linear
    } else {
        SCALE * linear.powf(POWER) - OFFSET
    }
}

pub fn srgb_eotf(code: f64) -> f64 {
    if code <= SRGB_THRESHOLD {
        code / SRGB_SLOPE
    } else {
        ((code + SRGB_OFFSET) / SRGB_SCALE).powf(SRGB_POWER)
    }
}

pub fn eotf(code: f64) -> f64 {
    if code < LINEAR_SLOPE * LINEAR_SEGMENT_END {
        code / LINEAR_SLOPE
    } else {
        ((code + OFFSET) / SCALE).powf(1.0 / POWER)
    }
}

pub fn working_to_rec709(working: Rgb) -> Rgb {
    display(apply(ap0_to_rec709(), working))
}

pub fn display(linear: Rgb) -> Rgb {
    linear.map(|channel| oetf(roll_off(non_negative_finite(channel))))
}

fn non_negative_finite(value: f64) -> f64 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}
