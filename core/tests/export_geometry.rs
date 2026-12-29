use framewell_core::export::call;
use serde_json::{Value, json};

fn expected_frames(duration_us: i64, num: i64, den: i64) -> Value {
    let request = json!({
        "op": "expectedFrames",
        "durationUs": duration_us,
        "rate": { "num": num, "den": den },
    });
    call(request).expect("expectedFrames succeeds")
}

#[test]
fn drop_frame_spans_count_frames_that_start_before_they_end() {
    assert_eq!(expected_frames(10_000_000, 30_000, 1_001), json!(300));
    assert_eq!(expected_frames(10_010_000, 30_000, 1_001), json!(300));
    assert_eq!(expected_frames(10_010_001, 30_000, 1_001), json!(301));
}

fn scaled_size(source_width: i64, source_height: i64, height_limit: Value) -> Value {
    let request = json!({
        "op": "scaledSize",
        "sourceWidth": source_width,
        "sourceHeight": source_height,
        "heightLimit": height_limit,
    });
    call(request).expect("scaledSize succeeds")
}

#[test]
fn render_size_fits_the_height_limit_and_keeps_even_dimensions() {
    assert_eq!(
        scaled_size(1921, 1081, json!(540)),
        json!({ "width": 960, "height": 540 })
    );
    assert_eq!(
        scaled_size(1920, 1080, Value::Null),
        json!({ "width": 1920, "height": 1080 })
    );
}

fn frame_count_matches(found: i64, expected: i64) -> Value {
    let request = json!({
        "op": "frameCountMatches",
        "found": found,
        "expected": expected,
    });
    call(request).expect("frameCountMatches succeeds")
}

#[test]
fn a_part_short_of_its_expected_frames_does_not_match() {
    assert_eq!(frame_count_matches(300, 300), json!(true));
    assert_eq!(frame_count_matches(299, 300), json!(false));
}

#[test]
fn a_portrait_nine_by_sixteen_source_scales_to_its_height_with_even_width() {
    let size = scaled_size(1080, 1920, json!(1080));
    assert_eq!(size["height"], 1080);
    let width = size["width"].as_i64().expect("width is a number");
    assert_eq!(width % 2, 0);
    assert!((width - 607).abs() <= 1, "{size}");
    assert_eq!(
        scaled_size(1080, 1920, Value::Null),
        json!({ "width": 1080, "height": 1920 })
    );
}
