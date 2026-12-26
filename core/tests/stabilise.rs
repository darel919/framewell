use framewell_core::base64;
use framewell_core::stabilise::call;
use serde_json::{Value, json};

const WIDTH: usize = 96;
const HEIGHT: usize = 54;
const FRAME_STEP_US: i64 = 200_000;

#[test]
fn correction_moves_less_between_frames_than_the_shaky_source() {
    let report = call(json!({ "op": "analyse", "frames": shaky_frames(60) })).expect("analysis");
    let before = report["meanMotionBefore"].as_f64().expect("before motion");
    let after = report["meanMotionAfter"].as_f64().expect("after motion");
    assert!(before > 0.0, "shake was not detected: {before}");
    assert!(
        after < before,
        "motion after correction ({after}) is not below the source ({before})"
    );
}

#[test]
fn a_single_frame_cannot_be_stabilised() {
    assert!(call(json!({ "op": "analyse", "frames": shaky_frames(1) })).is_err());
}

fn shaky_frames(count: usize) -> Vec<Value> {
    (0..count)
        .map(|index| {
            let (shift_x, shift_y) = shake(index);
            json!({
                "timeUs": index as i64 * FRAME_STEP_US,
                "width": WIDTH,
                "height": HEIGHT,
                "argb": base64::encode(&scene(shift_x, shift_y)),
            })
        })
        .collect()
}

fn shake(index: usize) -> (i64, i64) {
    let phase = index as f32;
    (
        (5.0 * (0.9 * phase).sin()).round() as i64,
        (3.0 * (1.7 * phase).cos()).round() as i64,
    )
}

fn scene(shift_x: i64, shift_y: i64) -> Vec<u8> {
    (0..HEIGHT)
        .flat_map(|y| {
            (0..WIDTH).flat_map(move |x| {
                let level = texture(x as i64 - shift_x, y as i64 - shift_y);
                [level, level, level, 0xFF]
            })
        })
        .collect()
}

fn texture(x: i64, y: i64) -> u8 {
    let x = x.clamp(0, WIDTH as i64 - 1) as u64;
    let y = y.clamp(0, HEIGHT as i64 - 1) as u64;
    let mut hash = x.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ y.wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    hash ^= hash >> 29;
    hash = hash.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    (hash >> 56) as u8
}

#[test]
fn planning_uses_integrated_source_times_and_rejects_a_single_sample() {
    let mut request = json!({
        "op": "plan", "mediaWidth": 1920, "mediaHeight": 1080,
        "clip": {
            "startUs": 1_000_000, "sourceInUs": 50_000, "durationUs": 400_000,
            "speedKeys": [
                {"value": 2.0, "outEasing": "hold"},
                {"timeUs": 200_000, "value": 0.5}
            ]
        }
    });
    let plan = call(request.clone()).expect("two samples");
    assert_eq!(plan["frames"][0]["sourceUs"], 250_000);
    assert_eq!(plan["frames"][1]["sourceUs"], 500_000);
    request["clip"]["durationUs"] = json!(399_999);
    let error = call(request).expect_err("one sample is insufficient");
    assert!(error.contains("too short"));
}
