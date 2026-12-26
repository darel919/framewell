use crate::model::Rate;

pub const MICROS_PER_SECOND: i64 = 1_000_000;

pub fn time_us(rate: Rate, index: i64) -> i64 {
    let (num, den) = rate.parts();
    index * MICROS_PER_SECOND * den / num
}

pub fn index_at_or_after(rate: Rate, us: i64) -> i64 {
    let (num, den) = rate.parts();
    let scale = MICROS_PER_SECOND * den;
    (us * num + scale - 1) / scale
}

pub fn nominal(rate: Rate) -> i64 {
    let (num, den) = rate.parts();
    (num + den / 2) / den
}
