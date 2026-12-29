use framewell_core::model::{Clip, Easing, Keyframe, Rate};
use framewell_core::render::keyframe_value;
use framewell_core::retime::{
    RetimeError, SpeedCurve, audio_mapping, blend_wanted, frame_blend, speed_curve, speed_steps,
};

const SOURCE_US: i64 = 6_000_000;

fn ease_key(time_us: i64, value: f32) -> Keyframe {
    Keyframe {
        time_us,
        value,
        out_x: 0.42,
        out_y: 0.0,
        in_x: 0.58,
        in_y: 1.0,
        ..Keyframe::default()
    }
}

fn ramp_keys() -> Vec<Keyframe> {
    vec![
        ease_key(0, 1.0),
        ease_key(2_000_000, 0.25),
        ease_key(4_000_000, 1.0),
    ]
}

fn frame_us() -> i64 {
    Rate::new(30, 1).expect("positive rate").time_of(1)
}

fn reference_source_us(keys: &[Keyframe], timeline_us: i64) -> f64 {
    const STEP_US: i64 = 5_000;
    let mut total = 0.0;
    let mut start = 0;
    while start < timeline_us {
        let end = (start + STEP_US).min(timeline_us);
        let left = f64::from(keyframe_value(keys, start, 1.0));
        let right = f64::from(keyframe_value(keys, end, 1.0));
        total += 0.5 * (left + right) * (end - start) as f64;
        start = end;
    }
    total
}

#[test]
fn ramp_maps_source_length_and_sampled_times_within_one_frame() {
    let keys = ramp_keys();
    let curve = SpeedCurve::new(keys.clone(), 1.0).expect("valid ramp");
    let timeline_us = curve.timeline_for_source(SOURCE_US);

    let length_error = (curve.source_at(timeline_us) - SOURCE_US).abs();
    assert!(
        length_error <= frame_us(),
        "length off by {length_error} us"
    );

    for step in 1..=10 {
        let at = timeline_us * step / 10;
        let expected = reference_source_us(&keys, at);
        let actual = curve.source_at(at) as f64;
        assert!(
            (actual - expected).abs() <= frame_us() as f64,
            "sample at {at} us: source {actual} us, expected {expected} us"
        );
    }
}

#[test]
fn constant_and_hold_speeds_integrate_exactly() {
    let constant = SpeedCurve::new(Vec::new(), 0.5).expect("valid speed");
    assert_eq!(constant.source_at(1_000_000), 500_000);
    assert_eq!(constant.timeline_for_source(500_000), 1_000_000);

    let hold = Keyframe {
        time_us: 0,
        value: 1.0,
        out_easing: Easing::Hold,
        ..Keyframe::default()
    };
    let next = Keyframe {
        time_us: 1_000_000,
        value: 0.5,
        ..Keyframe::default()
    };
    let stepped = SpeedCurve::new(vec![hold, next], 1.0).expect("valid hold");
    assert_eq!(stepped.source_at(2_000_000), 1_500_000);
}

#[test]
fn frame_blend_is_halfway_between_frames_and_clamped_to_the_last_frame() {
    let rate = Rate::new(25, 1).expect("positive rate");

    let halfway = frame_blend(140_000, rate, 10);
    assert_eq!((halfway.lower, halfway.upper), (3, 4));
    assert!((halfway.upper_weight - 0.5).abs() < 1e-6);

    let exact = frame_blend(200_000, rate, 10);
    assert_eq!((exact.lower, exact.upper), (5, 5));
    assert!(exact.upper_weight.abs() < 1e-6);

    let past_end = frame_blend(1_000_000, rate, 10);
    assert_eq!((past_end.lower, past_end.upper), (10, 10));
}

#[test]
fn smooth_retime_blends_below_1x_and_inside_ramps() {
    let curve = SpeedCurve::new(ramp_keys(), 1.0).expect("valid ramp");
    assert!(blend_wanted(true, 0.5, false));
    assert!(!blend_wanted(false, 0.5, false));
    assert!(!blend_wanted(true, 2.0, false));
    assert!(curve.is_ramping_at(1_000_000));
    assert!(!curve.is_ramping_at(5_000_000));
    assert!(blend_wanted(
        true,
        curve.speed_at(1_000_000),
        curve.is_ramping_at(1_000_000)
    ));
}

#[test]
fn audio_pitch_is_held_when_preserved_and_follows_speed_otherwise() {
    let curve = SpeedCurve::new(vec![ease_key(0, 1.0), ease_key(2_000_000, 0.5)], 1.0)
        .expect("valid ramp to half speed");
    for at in [0, 500_000, 1_000_000, 2_000_000, 3_000_000] {
        let held = audio_mapping(&curve, at, true);
        let followed = audio_mapping(&curve, at, false);
        assert!(
            (held.pitch_ratio - 1.0).abs() < 1e-6,
            "pitch held at {at} us"
        );
        assert!((followed.pitch_ratio - curve.speed_at(at)).abs() < 1e-6);
        assert!((followed.tempo - curve.speed_at(at)).abs() < 1e-6);
        assert_eq!(held.source_us, curve.source_at(at));
    }
    let half_speed = audio_mapping(&curve, 3_000_000, false);
    assert!((440.0 * f64::from(half_speed.pitch_ratio) - 220.0).abs() < 1e-3);
}

#[test]
fn invalid_speed_curves_are_rejected() {
    assert_eq!(
        SpeedCurve::new(Vec::new(), 0.0).err(),
        Some(RetimeError::InvalidSpeed)
    );
    assert_eq!(
        SpeedCurve::new(vec![ease_key(0, -1.0)], 1.0).err(),
        Some(RetimeError::InvalidSpeed)
    );
    let overshoot = Keyframe {
        out_y: 1.5,
        ..ease_key(0, 1.0)
    };
    assert_eq!(
        SpeedCurve::new(vec![overshoot], 1.0).err(),
        Some(RetimeError::InvalidHandle)
    );
    assert_eq!(
        SpeedCurve::new(
            vec![ease_key(2_000_000, 1.0), ease_key(1_000_000, 1.0)],
            1.0
        )
        .err(),
        Some(RetimeError::UnorderedKeyframes)
    );
}

#[test]
fn speed_steps_follow_key_boundaries_and_integrated_source_deltas() {
    let clip = Clip {
        start_us: 1_000_000,
        duration_us: 90_000,
        preserve_pitch: false,
        speed_keys: vec![
            ease_key(0, 0.1),
            ease_key(50_000, 3.0),
            ease_key(50_001, 0.1),
        ],
        ..Clip::default()
    };
    let start = clip.start_us + 5_000;
    let steps = speed_steps(&clip, start, clip.end_us());
    assert_eq!(steps[0].start_us, start);
    assert_eq!(steps[0].source_offset_us, 0);
    assert!(
        steps
            .iter()
            .any(|step| step.end_us == clip.start_us + 50_000)
    );
    assert_eq!(steps.last().expect("last step").end_us, clip.end_us());
    let curve = speed_curve(&clip);
    for pair in steps.windows(2) {
        assert_eq!(pair[0].end_us, pair[1].start_us);
        assert!(pair[0].source_offset_us < pair[1].source_offset_us);
    }
    for step in steps {
        let from = curve.source_at(step.start_us - clip.start_us);
        let to = curve.source_at(step.end_us - clip.start_us);
        assert!(step.end_us - step.start_us > 1);
        assert_eq!(
            step.speed,
            (to - from) as f32 / (step.end_us - step.start_us) as f32
        );
        assert_eq!(step.pitch, step.speed);
    }
}
