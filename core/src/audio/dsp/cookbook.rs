use super::biquad::Coefficients;
use std::f64::consts::PI;

pub const MAX_FREQUENCY_FRACTION: f64 = 0.45;

fn omega(freq: f64, sample_rate: f64) -> (f64, f64) {
    let limited = freq.clamp(1.0, MAX_FREQUENCY_FRACTION * sample_rate);
    let w = 2.0 * PI * limited / sample_rate;
    (w.cos(), w.sin())
}

fn amplitude(gain_db: f64) -> f64 {
    10f64.powf(gain_db / 40.0)
}

pub fn low_shelf(freq: f64, gain_db: f64, sample_rate: f64) -> Coefficients {
    let (cos, sin) = omega(freq, sample_rate);
    let a = amplitude(gain_db);
    let beta = (2.0 * a).sqrt() * sin;
    Coefficients::normalized(
        [
            a * ((a + 1.0) - (a - 1.0) * cos + beta),
            2.0 * a * ((a - 1.0) - (a + 1.0) * cos),
            a * ((a + 1.0) - (a - 1.0) * cos - beta),
        ],
        [
            (a + 1.0) + (a - 1.0) * cos + beta,
            -2.0 * ((a - 1.0) + (a + 1.0) * cos),
            (a + 1.0) + (a - 1.0) * cos - beta,
        ],
    )
}

pub fn high_shelf(freq: f64, gain_db: f64, sample_rate: f64) -> Coefficients {
    let (cos, sin) = omega(freq, sample_rate);
    let a = amplitude(gain_db);
    let beta = (2.0 * a).sqrt() * sin;
    Coefficients::normalized(
        [
            a * ((a + 1.0) + (a - 1.0) * cos + beta),
            -2.0 * a * ((a - 1.0) + (a + 1.0) * cos),
            a * ((a + 1.0) + (a - 1.0) * cos - beta),
        ],
        [
            (a + 1.0) - (a - 1.0) * cos + beta,
            2.0 * ((a - 1.0) - (a + 1.0) * cos),
            (a + 1.0) - (a - 1.0) * cos - beta,
        ],
    )
}

pub fn peaking(freq: f64, gain_db: f64, q: f64, sample_rate: f64) -> Coefficients {
    let (cos, sin) = omega(freq, sample_rate);
    let a = amplitude(gain_db);
    let alpha = sin / (2.0 * q);
    Coefficients::normalized(
        [1.0 + alpha * a, -2.0 * cos, 1.0 - alpha * a],
        [1.0 + alpha / a, -2.0 * cos, 1.0 - alpha / a],
    )
}

pub fn notch(freq: f64, q: f64, sample_rate: f64) -> Coefficients {
    let (cos, sin) = omega(freq, sample_rate);
    let alpha = sin / (2.0 * q);
    Coefficients::normalized(
        [1.0, -2.0 * cos, 1.0],
        [1.0 + alpha, -2.0 * cos, 1.0 - alpha],
    )
}

pub fn high_pass(freq: f64, q: f64, sample_rate: f64) -> Coefficients {
    let (cos, sin) = omega(freq, sample_rate);
    let alpha = sin / (2.0 * q);
    Coefficients::normalized(
        [(1.0 + cos) / 2.0, -(1.0 + cos), (1.0 + cos) / 2.0],
        [1.0 + alpha, -2.0 * cos, 1.0 - alpha],
    )
}
