const US_PER_MILLI: i64 = 1_000;
const US_PER_SECOND: i64 = 1_000_000;
const US_PER_MINUTE: i64 = 60 * US_PER_SECOND;
const US_PER_HOUR: i64 = 60 * US_PER_MINUTE;
const MAX_INTEGER_DIGITS: usize = 18;
const MAX_FRACTION_DIGITS: usize = 9;

pub fn cue_span(line: &str) -> Option<(i64, i64)> {
    let (start, rest) = line.split_once("-->")?;
    let end = rest.split_whitespace().next()?;
    Some((clock(start.trim())?, clock(end)?))
}

pub fn timestamp(token: &str) -> Option<i64> {
    clock(token).or_else(|| offset(token))
}

pub fn clock(token: &str) -> Option<i64> {
    let parts: Vec<&str> = token.split(':').collect();
    let (hours, minutes, seconds) = match parts.as_slice() {
        [minutes, seconds] => (0, *minutes, *seconds),
        [hours, minutes, seconds] => (integer(hours)?, *minutes, *seconds),
        _ => return None,
    };
    hours
        .checked_mul(US_PER_HOUR)?
        .checked_add(bounded(minutes, 60)?.checked_mul(US_PER_MINUTE)?)?
        .checked_add(seconds_micros(seconds)?)
}

fn seconds_micros(text: &str) -> Option<i64> {
    let (whole, fraction) = match text.split_once(['.', ',']) {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (text, None),
    };
    let micros = bounded(whole, 60)?.checked_mul(US_PER_SECOND)?;
    match fraction {
        Some(digits) => micros.checked_add(fraction_micros(digits, US_PER_SECOND)?),
        None => Some(micros),
    }
}

fn offset(token: &str) -> Option<i64> {
    let (number, unit_us) = [
        ("ms", US_PER_MILLI),
        ("h", US_PER_HOUR),
        ("m", US_PER_MINUTE),
        ("s", US_PER_SECOND),
    ]
    .into_iter()
    .find_map(|(suffix, unit)| token.strip_suffix(suffix).map(|number| (number, unit)))?;
    scaled(number, unit_us)
}

fn scaled(number: &str, unit_us: i64) -> Option<i64> {
    match number.split_once('.') {
        Some((whole, fraction)) => integer(whole)?
            .checked_mul(unit_us)?
            .checked_add(fraction_micros(fraction, unit_us)?),
        None => integer(number)?.checked_mul(unit_us),
    }
}

fn fraction_micros(digits: &str, unit_us: i64) -> Option<i64> {
    if digits.is_empty() || digits.len() > MAX_FRACTION_DIGITS || !all_digits(digits) {
        return None;
    }
    let value = i128::from(digits.parse::<u64>().ok()?);
    let scale = 10_i128.pow(u32::try_from(digits.len()).ok()?);
    i64::try_from(value * i128::from(unit_us) / scale).ok()
}

fn bounded(text: &str, limit: i64) -> Option<i64> {
    integer(text).filter(|value| *value < limit)
}

fn integer(text: &str) -> Option<i64> {
    if text.is_empty() || text.len() > MAX_INTEGER_DIGITS || !all_digits(text) {
        return None;
    }
    text.parse().ok()
}

fn all_digits(text: &str) -> bool {
    text.bytes().all(|byte| byte.is_ascii_digit())
}
