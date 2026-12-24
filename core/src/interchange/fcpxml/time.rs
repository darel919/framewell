const MICROS_PER_SECOND: i64 = 1_000_000;

pub fn seconds(us: i64) -> String {
    let us = us.max(0);
    let divisor = gcd(us, MICROS_PER_SECOND);
    let (numerator, denominator) = (us / divisor, MICROS_PER_SECOND / divisor);
    if denominator == 1 {
        format!("{numerator}s")
    } else {
        format!("{numerator}/{denominator}s")
    }
}

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
