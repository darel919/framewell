use crate::model::Rate;

const MICROS_PER_SECOND: f64 = 1_000_000.0;
const RATE_TOLERANCE: f64 = 0.0003;
const COMMON_RATES: [(u32, u32); 8] = [
    (24_000, 1_001),
    (24, 1),
    (25, 1),
    (30_000, 1_001),
    (30, 1),
    (50, 1),
    (60_000, 1_001),
    (60, 1),
];

pub fn snap_frame_rate(intervals: i64, span_us: i64) -> Option<Rate> {
    if intervals <= 0 || span_us <= 0 {
        return None;
    }
    let measured = intervals as f64 * MICROS_PER_SECOND / span_us as f64;
    let (num, den) = COMMON_RATES
        .into_iter()
        .min_by(|a, b| distance(*a, measured).total_cmp(&distance(*b, measured)))?;
    let per_second = per_second(num, den);
    let relative_error = (measured - per_second).abs() / per_second;
    if relative_error > RATE_TOLERANCE {
        return None;
    }
    Rate::new(num, den)
}

fn distance(rate: (u32, u32), measured: f64) -> f64 {
    (measured - per_second(rate.0, rate.1)).abs()
}

fn per_second(num: u32, den: u32) -> f64 {
    f64::from(num) / f64::from(den)
}
