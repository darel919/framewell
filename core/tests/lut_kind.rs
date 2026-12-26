use framewell_core::model::{Clip, ColorGrade, LutColourSpace, LutKind, SourceProfile};
use framewell_core::render::requests::call;
use serde_json::{Value, json};

fn clip(profile: SourceProfile, lut_kind: LutKind, lut_path: Option<&str>) -> Clip {
    Clip {
        source_profile: profile,
        lut_path: lut_path.map(str::to_string),
        lut_intensity: 0.4,
        lut_kind,
        ..Clip::default()
    }
}

fn log_clip() -> Clip {
    clip(
        SourceProfile::AppleLog2,
        LutKind::Conversion,
        Some("log.cube"),
    )
}

fn visual_plan(clip: &Clip, opaque: bool) -> Value {
    call(json!({
        "op": "clipVisual",
        "clip": clip,
        "outputWidth": 1920,
        "outputHeight": 1080,
        "adjustment": false,
        "effects": true,
        "opaque": opaque,
    }))
    .expect("visual plan")
}

fn look_intensity(clip: &Clip) -> Value {
    let plan = call(json!({
        "op": "gradePlan",
        "color": ColorGrade::default(),
        "lutIntensity": clip.lut_intensity,
        "lutKind": clip.lut_kind,
    }))
    .expect("grade plan");
    plan["lutIntensity"].clone()
}

fn assert_close(value: &Value, expected: f64) {
    let actual = value.as_f64().expect("number");
    assert!((actual - expected).abs() < 1e-6, "{actual} != {expected}");
}

#[test]
fn apple_log2_without_a_lut_uses_the_built_in_conversion() {
    let plan = visual_plan(&clip(SourceProfile::AppleLog2, LutKind::Look, None), true);
    assert_eq!(plan["input"], json!("builtIn"));
}

#[test]
fn conversion_lut_replaces_the_built_in_conversion_and_runs_the_effect_pass() {
    let plan = visual_plan(&log_clip(), true);
    assert_eq!(plan["input"], json!("conversionLut"));
    assert_eq!(plan["effectPass"], json!(true));
}

#[test]
fn conversion_lut_is_never_applied_again_as_a_look() {
    assert_close(&look_intensity(&log_clip()), 0.0);
}

#[test]
fn look_lut_keeps_the_built_in_conversion_and_applies_at_its_intensity() {
    let look = clip(SourceProfile::AppleLog2, LutKind::Look, Some("look.cube"));
    assert_eq!(visual_plan(&look, true)["input"], json!("builtIn"));
    assert_close(&look_intensity(&look), 0.4);
}

#[test]
fn conversion_kind_without_a_lut_converts_nothing() {
    let unset = clip(SourceProfile::Auto, LutKind::Conversion, None);
    assert_eq!(visual_plan(&unset, true)["input"], json!("none"));
}

#[test]
fn lut_colour_space_defaults_to_rec709_and_round_trips_hdr_choices() {
    let default_clip = Clip::default();
    let mut value = serde_json::to_value(&default_clip).unwrap();
    assert!(value.get("lutColourSpace").is_none());
    assert_eq!(
        serde_json::from_value::<Clip>(value.clone())
            .unwrap()
            .lut_colour_space,
        LutColourSpace::Rec709
    );
    value["lutColourSpace"] = json!("hlg");
    let clip: Clip = serde_json::from_value(value).unwrap();
    assert_eq!(clip.lut_colour_space, LutColourSpace::Hlg);
    assert_eq!(
        serde_json::to_value(clip).unwrap()["lutColourSpace"],
        json!("hlg")
    );
}
