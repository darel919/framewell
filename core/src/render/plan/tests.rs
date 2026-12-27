use super::*;
use serde_json::{Value, json};

fn request(held: Value) -> VisualRequest {
    serde_json::from_value(json!({
        "clip": {
            "id": "clip-1",
            "enabled": true,
            "startUs": 0,
            "durationUs": 1000
        },
        "outputWidth": 1920,
        "outputHeight": 1080,
        "adjustment": false,
        "effects": true,
        "opaque": true,
        "held": held
    }))
    .expect("visual request decodes")
}

#[test]
fn a_held_source_profile_makes_the_clip_unavailable_instead_of_its_default_transform() {
    let plan = visual_plan(request(json!([
        { "owner": "clip-1", "field": "sourceProfile", "raw": "\"appleLog3\"" }
    ])));

    assert!(plan.unavailable);
    assert!(
        plan.effect_pass,
        "an opaque clip must still reach the effect pass"
    );
}

#[test]
fn a_clip_without_held_values_is_available() {
    let plan = visual_plan(request(json!([])));

    assert!(!plan.unavailable);
}
