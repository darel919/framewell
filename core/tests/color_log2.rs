use framewell_core::color::log2::{decode, decode_to_ap0, encode};

fn assert_close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} != {expected}"
    );
}

fn assert_rgb_close(actual: [f64; 3], expected: [f64; 3], tolerance: f64) {
    for (value, want) in actual.iter().zip(expected) {
        assert_close(*value, want, tolerance);
    }
}

#[test]
fn eighteen_percent_grey_encodes_to_the_prd_code_value() {
    assert_close(encode(0.18), 0.488272, 1e-6);
    assert_close(decode(encode(0.18)), 0.18, 1e-12);
}

#[test]
fn log_round_trips_across_the_black_and_linear_segments() {
    for linear in [-0.05641088, 0.0, 0.01, 0.18, 1.0, 12.0] {
        assert_close(decode(encode(linear)), linear, 1e-9);
    }
}

#[test]
fn apple_wide_gamut_vector_converts_to_ap0() {
    let expected = [0.160301834, 0.091222728, 0.026405706];
    assert_rgb_close(decode_to_ap0([0.5, 0.4, 0.3]), expected, 1e-7);
}

#[test]
fn eighteen_percent_grey_stays_neutral_in_the_working_space() {
    assert_rgb_close(decode_to_ap0([encode(0.18); 3]), [0.18; 3], 1e-9);
}
