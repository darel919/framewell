const DENORMAL_LIMIT: f64 = 1e-30;
const MIN_SAMPLE_RATE: u32 = 8_000;
const MAX_SAMPLE_RATE: u32 = 384_000;

pub fn finite_or_zero(sample: f32) -> f32 {
    if sample.is_finite() { sample } else { 0.0 }
}

pub fn clamp_param(value: f32, min: f32, max: f32, fallback: f32) -> f64 {
    let clamped = if value.is_nan() {
        fallback
    } else {
        value.clamp(min, max)
    };
    f64::from(clamped)
}

pub fn flush_denormal(value: f64) -> f64 {
    if value.abs() < DENORMAL_LIMIT {
        0.0
    } else {
        value
    }
}

pub fn clamp_sample_rate(sample_rate: u32) -> u32 {
    sample_rate.clamp(MIN_SAMPLE_RATE, MAX_SAMPLE_RATE)
}
