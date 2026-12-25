use crate::model::Us;

const END_TOLERANCE_MS: i64 = 50;
const MICROS_PER_MILLI: Us = 1_000;

pub fn window_position(window_start_us: Us, window_duration_us: Us, position_ms: i64) -> Us {
    let scaled_us = position_ms * MICROS_PER_MILLI;
    window_start_us + scaled_us.clamp(0, window_duration_us.max(0))
}

pub fn window_offset_ms(origin_us: Us, position_us: Us) -> i64 {
    (position_us - origin_us).max(0) / MICROS_PER_MILLI
}

pub fn is_at_end(position_ms: i64, duration_ms: Option<i64>) -> bool {
    duration_ms.is_some_and(|duration| position_ms >= duration - END_TOLERANCE_MS)
}
