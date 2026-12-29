use crate::audio::mixdown::time;
use crate::model::Us;

pub(super) fn played_frames(consumed: i64, written: i64, presented: i64) -> i64 {
    let queued = written - presented.min(written);
    (consumed - queued).max(0)
}

pub(super) fn position_us(from_us: Us, frames: i64, end_us: Us) -> Us {
    (from_us + time(frames)).min(end_us)
}
