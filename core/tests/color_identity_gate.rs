use framewell_core::color::reference::{SignalRange, decode_signal, quantize_signal};
use framewell_core::render::golden::identity::check;

fn ramp(low: u16, high: u16) -> Vec<[u16; 3]> {
    (low..=high).map(|code| [code, code, code]).collect()
}

fn requantised(
    codes: &[[u16; 3]],
    bit_depth: u8,
    decode: SignalRange,
    encode: SignalRange,
) -> Vec<[u16; 3]> {
    codes
        .iter()
        .map(|pixel| {
            pixel.map(|code| {
                let signal = decode_signal(code, bit_depth, decode).expect("code is in range");
                quantize_signal(signal, bit_depth, encode).expect("depth is valid")
            })
        })
        .collect()
}

#[test]
fn eight_bit_limited_round_trip_is_exact_and_keeps_the_extrema() {
    let reference = ramp(16, 235);
    let sample = requantised(&reference, 8, SignalRange::Limited, SignalRange::Limited);
    assert_eq!(sample, reference);
    assert_eq!(check(&reference, &sample, 8), Ok(()));
    assert_eq!(sample.first(), Some(&[16, 16, 16]));
    assert_eq!(sample.last(), Some(&[235, 235, 235]));
}

#[test]
fn ten_bit_limited_round_trip_passes_the_two_code_limit() {
    let reference = ramp(64, 940);
    let sample = requantised(&reference, 10, SignalRange::Limited, SignalRange::Limited);
    assert_eq!(check(&reference, &sample, 10), Ok(()));
}

#[test]
fn an_eight_bit_bottleneck_fails_the_ten_bit_identity() {
    let reference = ramp(64, 940);
    let bottlenecked: Vec<[u16; 3]> = reference
        .iter()
        .map(|pixel| pixel.map(|code| (code >> 2) << 2))
        .collect();
    assert!(check(&reference, &bottlenecked, 10).is_err());
}

#[test]
fn a_full_range_decode_of_limited_codes_fails_the_extrema_check() {
    let reference = ramp(16, 235);
    let wrong = requantised(&reference, 8, SignalRange::Limited, SignalRange::Full);
    assert!(check(&reference, &wrong, 8).is_err());
}

#[test]
fn a_within_limit_swap_breaks_ramp_monotonicity() {
    let reference: Vec<[u16; 3]> = vec![[100, 100, 100], [101, 101, 101], [102, 102, 102]];
    let swapped: Vec<[u16; 3]> = vec![[100, 100, 100], [102, 102, 102], [101, 101, 101]];
    let error = check(&reference, &swapped, 8).expect_err("ramp is not monotonic");
    assert!(error.contains("ramp"), "{error}");
}

#[test]
fn a_two_code_plateau_inside_the_limit_still_fails_the_identity() {
    let reference = ramp(64, 940);
    let plateaus: Vec<[u16; 3]> = reference
        .iter()
        .map(|pixel| pixel.map(|code| code & !1))
        .collect();
    let error = check(&reference, &plateaus, 10).expect_err("adjacent codes must stay distinct");
    assert!(error.contains("plateau"), "{error}");
}

#[test]
fn the_identity_check_rejects_empty_input_and_unknown_depths() {
    assert!(check(&[], &[], 8).is_err());
    let reference = ramp(0, 3);
    assert!(check(&reference, &reference, 12).is_err());
}
