use framewell_core::model::{Easing, Keyframe};
use framewell_core::render::{keyframe_value, split_keys};

const HOLD_KEYS: &str = r#"[
    {"timeUs":0,"value":10.0,"outEasing":"hold"},
    {"timeUs":1000,"value":50.0}
]"#;

#[test]
fn hold_segment_keeps_its_value_until_the_next_key() {
    let keys: Vec<Keyframe> = serde_json::from_str(HOLD_KEYS).expect("hold keys decode");
    assert_eq!(keys[0].out_easing, Easing::Hold);
    assert_eq!(keys[1].out_easing, Easing::Bezier);
    for time in [0, 1, 499, 999] {
        assert_eq!(keyframe_value(&keys, time, 0.0), 10.0);
    }
    assert_eq!(keyframe_value(&keys, 1_000, 0.0), 50.0);

    let (early, late) = split_keys(&keys, 300);
    assert_eq!(keyframe_value(&early, 299, 0.0), 10.0);
    assert_eq!(keyframe_value(&late, 699, 0.0), 10.0);
    assert_eq!(keyframe_value(&late, 700, 0.0), 50.0);

    let encoded = serde_json::to_value(&keys[0]).expect("key encodes");
    assert_eq!(encoded["outEasing"], "hold");
    let decoded: Keyframe = serde_json::from_value(encoded).expect("key decodes");
    assert_eq!(decoded, keys[0]);
}

const HOLD_BESIDE_BEZIER: &str = r#"[
    {"timeUs":0,"value":0.0,"outX":0.33333334,"outY":0.33333334,"inX":0.6666667,"inY":0.6666667},
    {"timeUs":1000,"value":100.0,"outEasing":"hold"},
    {"timeUs":2000,"value":200.0}
]"#;

#[test]
fn hold_changes_only_its_own_segment_and_a_hold_on_the_last_key_does_nothing() {
    let keys: Vec<Keyframe> = serde_json::from_str(HOLD_BESIDE_BEZIER).expect("keys decode");
    assert!((keyframe_value(&keys, 500, 0.0) - 50.0).abs() < 1e-3);
    for time in [1_000, 1_500, 1_999] {
        assert_eq!(keyframe_value(&keys, time, 0.0), 100.0);
    }
    assert_eq!(keyframe_value(&keys, 2_000, 0.0), 200.0);

    let last_held: Vec<Keyframe> = serde_json::from_str(
        r#"[
            {"timeUs":0,"value":0.0,"outX":0.33333334,"outY":0.33333334,"inX":0.6666667,"inY":0.6666667},
            {"timeUs":1000,"value":100.0,"outEasing":"hold"}
        ]"#,
    )
    .expect("keys decode");
    assert!((keyframe_value(&last_held, 500, 0.0) - 50.0).abs() < 1e-3);
    assert_eq!(keyframe_value(&last_held, 1_000, 0.0), 100.0);
    assert_eq!(keyframe_value(&last_held, 5_000, 0.0), 100.0);
}

#[test]
fn keys_without_an_easing_field_load_as_bezier() {
    let key: Keyframe = serde_json::from_str(r#"{"timeUs":0,"value":1.0}"#).expect("key decodes");
    assert_eq!(key.out_easing, Easing::Bezier);
}

#[test]
fn unknown_easing_names_are_rejected() {
    let text = r#"{"timeUs":0,"value":1.0,"outEasing":"linear"}"#;
    assert!(serde_json::from_str::<Keyframe>(text).is_err());
}
