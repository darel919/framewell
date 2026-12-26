use super::gamut::{Rgb, apply, awg_to_ap0};

const R0: f64 = -0.05641088;
const R_THRESHOLD: f64 = 0.01;
const SIGMA: f64 = 47.28711236;
const BETA: f64 = 0.00964052;
const GAMMA: f64 = 0.08550479;
const DELTA: f64 = 0.69336945;
const CODE_THRESHOLD: f64 = SIGMA * (R_THRESHOLD - R0) * (R_THRESHOLD - R0);

pub struct Curve {
    pub r0: f64,
    pub sigma: f64,
    pub beta: f64,
    pub gamma: f64,
    pub delta: f64,
    pub code_threshold: f64,
}

pub const CURVE: Curve = Curve {
    r0: R0,
    sigma: SIGMA,
    beta: BETA,
    gamma: GAMMA,
    delta: DELTA,
    code_threshold: CODE_THRESHOLD,
};

pub fn encode(linear: f64) -> f64 {
    if linear >= R_THRESHOLD {
        GAMMA * (linear + BETA).log2() + DELTA
    } else if linear >= R0 {
        SIGMA * (linear - R0) * (linear - R0)
    } else {
        0.0
    }
}

pub fn decode(code: f64) -> f64 {
    if code >= CODE_THRESHOLD {
        2.0_f64.powf((code - DELTA) / GAMMA) - BETA
    } else if code >= 0.0 {
        (code / SIGMA).sqrt() + R0
    } else {
        R0
    }
}

pub fn encode_rgb(linear: Rgb) -> Rgb {
    linear.map(encode)
}

pub fn decode_rgb(code: Rgb) -> Rgb {
    code.map(decode)
}

pub fn decode_to_ap0(code: Rgb) -> Rgb {
    apply(awg_to_ap0(), decode_rgb(code))
}
