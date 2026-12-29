use framewell_core::base64;
use framewell_core::model::Clip;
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
fn readable_gopro_camera_orientation_metadata_assists_visual_stabilisation() {
    let mut frames = shaky_frames(5);
    for (index, frame) in frames.iter_mut().enumerate() {
        frame["sourceUs"] = json!(100_000 + index as i64 * FRAME_STEP_US);
    }
    let report = call(json!({
        "op": "analyse",
        "frames": frames,
        "motionTracks": gopro_orientation_track(),
    }))
    .expect("metadata-assisted analysis");
    assert_eq!(report["motionSource"], json!("goProGpmf"));
    let corrections = report["corrections"].as_array().expect("corrections");
    assert!(corrections.iter().any(|sample| {
        sample["rotation"]
            .as_f64()
            .is_some_and(|value| value.abs() > 0.1)
    }));
}

#[test]
fn unsupported_motion_payloads_report_visual_analysis() {
    let report = call(json!({
        "op": "analyse",
        "frames": shaky_frames(5),
        "motionTracks": [{
            "samples": [
                { "timeUs": 0, "data": base64::encode(b"unknown") },
                { "timeUs": 1_000_000, "data": base64::encode(b"unknown") },
            ]
        }],
    }))
    .expect("visual fallback analysis");
    assert_eq!(report["motionSource"], json!("visual"));
}

#[test]
fn metadata_rotation_is_applied_and_removed_with_the_other_stabilisation_keys() {
    let clip = Clip {
        id: "clip".into(),
        duration_us: 1_000_000,
        ..Clip::default()
    };
    let edits = call(json!({
        "op": "apply",
        "clip": clip,
        "analysis": {
            "inputAspect": 16.0 / 9.0,
            "zoom": 1.0,
            "meanMotionBefore": 0.0,
            "meanMotionAfter": 0.0,
            "motionSource": "goProGpmf",
            "corrections": [
                { "timeUs": 0, "x": 0.0, "y": 0.0, "rotation": 3.0 },
                { "timeUs": 1_000_000, "x": 0.0, "y": 0.0, "rotation": -3.0 },
            ],
        },
        "outputAspect": 16.0 / 9.0,
    }))
    .expect("stabilisation apply");
    let updated = edits[0]["clip"].clone();
    let rotations = updated["keyframes"]["rotation"]
        .as_array()
        .expect("rotation keyframes");
    assert!(
        rotations
            .iter()
            .any(|key| { key["value"].as_f64().is_some_and(|value| value.abs() > 0.1) })
    );
    let removed = call(json!({ "op": "remove", "clip": updated })).expect("stabilisation remove");
    assert!(removed[0]["clip"]["keyframes"]["rotation"].is_null());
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

fn gopro_orientation_track() -> Value {
    json!([{
        "samples": [
            { "timeUs": 0, "data": base64::encode(&orientation_payload([0.0, 15.0, 30.0])) },
            { "timeUs": 600_000, "data": base64::encode(&orientation_payload([45.0, 30.0, 15.0])) },
        ]
    }])
}

fn orientation_payload(degrees: [f32; 3]) -> Vec<u8> {
    let mut scales = Vec::new();
    scales.extend(32_767_u32.to_be_bytes());
    let scale = klv(b"SCAL", b'L', 4, 1, &scales);
    let mut quaternions = Vec::new();
    for roll in degrees {
        let half = roll.to_radians() / 2.0;
        for component in [half.cos(), 0.0, 0.0, half.sin()] {
            let encoded = (component * 32_767.0).round() as i16;
            quaternions.extend(encoded.to_be_bytes());
        }
    }
    let orientation = klv(b"CORI", b's', 8, 3, &quaternions);
    let stream = [scale, orientation].concat();
    let stream = klv(b"STRM", b'\0', 1, stream.len(), &stream);
    klv(b"DEVC", b'\0', 1, stream.len(), &stream)
}

fn klv(key: &[u8; 4], kind: u8, size: u8, count: usize, value: &[u8]) -> Vec<u8> {
    let mut entry = Vec::new();
    entry.extend(key);
    entry.push(kind);
    entry.push(size);
    entry.extend(u16::try_from(count).expect("GPMF count fits").to_be_bytes());
    entry.extend(value);
    while entry.len() % 4 != 0 {
        entry.push(0);
    }
    entry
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
