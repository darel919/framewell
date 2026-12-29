use crate::model::Rate;

pub const MICROS_PER_SECOND: i64 = 1_000_000;

pub fn time_us(rate: Rate, index: i64) -> i64 {
    let (num, den) = rate.parts();
    let micros =
        i128::from(index) * i128::from(MICROS_PER_SECOND) * i128::from(den) / i128::from(num);
    i64::try_from(micros).unwrap_or(i64::MAX)
}

pub fn index_at_or_after(rate: Rate, us: i64) -> i64 {
    let (num, den) = rate.parts();
    let scale = i128::from(MICROS_PER_SECOND) * i128::from(den);
    let index = (i128::from(us) * i128::from(num) + scale - 1) / scale;
    i64::try_from(index).unwrap_or(i64::MAX)
}

pub fn nominal(rate: Rate) -> i64 {
    let (num, den) = rate.parts();
    (num + den / 2) / den
}
