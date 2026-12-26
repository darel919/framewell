use super::gamut::{Rgb, ap0_to_rec709, apply};

pub const SHOULDER_START: f64 = 0.8;
const LINEAR_SEGMENT_END: f64 = 0.018;
const LINEAR_SLOPE: f64 = 4.5;
const POWER: f64 = 0.45;
const SCALE: f64 = 1.099;
const OFFSET: f64 = 0.099;

pub fn roll_off(linear: f64) -> f64 {
    if linear <= SHOULDER_START {
        linear
    } else {
        let excess = (linear - SHOULDER_START) / (1.0 - SHOULDER_START);
        SHOULDER_START + (1.0 - SHOULDER_START) * excess / (1.0 + excess)
    }
}

pub fn oetf(linear: f64) -> f64 {
    if linear < LINEAR_SEGMENT_END {
        LINEAR_SLOPE * linear
    } else {
        SCALE * linear.powf(POWER) - OFFSET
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
    linear.map(|channel| oetf(roll_off(channel.max(0.0))))
}
