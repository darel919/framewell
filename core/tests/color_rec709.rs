use framewell_core::color::rec709::{eotf, working_to_rec709};

fn assert_close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} != {expected}"
    );
}

fn display_value(linear: f64) -> f64 {
    working_to_rec709([linear; 3])[0]
}

#[test]
fn eighteen_percent_grey_keeps_its_display_luminance() {
    for channel in working_to_rec709([0.18; 3]) {
        assert_close(eotf(channel), 0.18, 1e-9);
    }
}

#[test]
fn eighteen_percent_grey_encodes_to_the_rec709_code_value() {
    assert_close(display_value(0.18), 0.409008, 1e-6);
}

#[test]
fn output_rises_monotonically_from_black_through_highlights() {
    let values: Vec<f64> = (0..=40_000_u32)
        .map(|step| display_value(f64::from(step) * 0.0005))
        .collect();
    assert!(values.windows(2).all(|pair| pair[0] < pair[1]));
}

#[test]
fn highlights_stay_distinct_below_white() {
    let ramp = [1.0, 2.0, 4.0, 8.0, 16.0, 64.0].map(display_value);
    assert!(ramp.windows(2).all(|pair| pair[1] - pair[0] > 1e-4));
    assert!(ramp.iter().all(|&code| code < 1.0));
}

#[test]
fn extreme_highlights_never_clip_to_white() {
    for linear in [1e3, 1e6, 1e9] {
        assert!(display_value(linear) < 1.0);
    }
}

#[test]
fn the_shader_transform_exists_only_for_apple_log_2() {
    let ask = |profile: &str| {
        framewell_core::color::call(serde_json::json!({
            "op": "inputTransform",
            "profile": profile,
        }))
        .expect("colour request succeeds")
    };
    assert!(ask("rec709").is_null());
    assert_eq!(ask("appleLog2")["rows"].as_array().map(Vec::len), Some(3));
}
