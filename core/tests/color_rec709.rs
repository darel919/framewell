use framewell_core::color::rec709::{eotf, working_to_rec709};

fn assert_close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} != {expected}"
    );
}

#[test]
fn eighteen_percent_grey_keeps_its_display_luminance() {
    for channel in working_to_rec709([0.18; 3]) {
        assert_close(eotf(channel), 0.18, 1e-9);
    }
}

#[test]
fn highlights_compress_toward_white_without_clipping() {
    let ramp = [0.18, 1.0, 2.0, 4.0, 12.0].map(|grey| working_to_rec709([grey; 3])[0]);
    assert!(ramp.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(ramp.iter().all(|&code| code < 1.0));
}
