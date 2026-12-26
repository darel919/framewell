use std::sync::OnceLock;

use framewell_core::compositor::{Domain, Frame, Layer, Output, compose, progress_at};
use framewell_core::model::{Clip, Transition, TransitionKind};
use framewell_core::render::grain::GrainAtlas;
use framewell_core::render::requests::call;
use serde_json::{Value, json};

const TOLERANCE: f32 = 1e-5;
const CLIP_US: i64 = 2_000_000;
const EDGE_US: i64 = 1_000_000;
const MIDPOINT_US: i64 = CLIP_US - EDGE_US / 2;

fn atlas() -> &'static GrainAtlas {
    static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
    ATLAS.get_or_init(GrainAtlas::generate)
}

fn solid(width: usize, height: usize, rgba: [f32; 4]) -> Frame {
    Frame::new(width, height, vec![rgba; width * height]).expect("non-empty frame")
}

fn render_at(layers: &[Layer<'_>], width: usize, height: usize, time_us: i64) -> Frame {
    let output = Output {
        width,
        height,
        time_us,
        domain: Domain::Display,
        graphics_white_nits: framewell_core::model::DEFAULT_GRAPHICS_WHITE_NITS,
    };
    compose(layers, output, atlas())
}

fn assert_pixel(actual: [f32; 4], expected: [f32; 4]) {
    for (value, want) in actual.iter().zip(expected) {
        assert!(
            (*value - want).abs() < TOLERANCE,
            "{actual:?} != {expected:?}"
        );
    }
}

fn clip_with_outgoing(kind: TransitionKind) -> Clip {
    Clip {
        duration_us: CLIP_US,
        transition_out: Some(Transition {
            kind,
            duration_us: EDGE_US,
            ..Transition::default()
        }),
        ..Clip::default()
    }
}

#[test]
fn outgoing_dissolve_is_half_transparent_at_its_midpoint() {
    let source = solid(1, 1, [0.8, 0.8, 0.8, 1.0]);
    let clip = clip_with_outgoing(TransitionKind::CrossDissolve);
    let layers = [Layer {
        source: &source,
        clip: &clip,
        lut: None,
        transition: None,
    }];
    assert_pixel(
        render_at(&layers, 1, 1, MIDPOINT_US).pixel(0, 0),
        [0.8, 0.8, 0.8, 0.5],
    );
    assert_pixel(
        render_at(&layers, 1, 1, 0).pixel(0, 0),
        [0.8, 0.8, 0.8, 1.0],
    );
}

#[test]
fn outgoing_wipe_keeps_the_pixels_left_of_its_edge_at_its_midpoint() {
    let source = solid(2, 1, [0.6, 0.6, 0.6, 1.0]);
    let clip = clip_with_outgoing(TransitionKind::Wipe);
    let layers = [Layer {
        source: &source,
        clip: &clip,
        lut: None,
        transition: None,
    }];
    let rendered = render_at(&layers, 2, 1, MIDPOINT_US);
    assert_pixel(rendered.pixel(0, 0), [0.6, 0.6, 0.6, 1.0]);
    assert_pixel(rendered.pixel(1, 0), [0.0, 0.0, 0.0, 0.0]);
}

#[test]
fn render_plan_ramps_the_outgoing_edge_down_to_the_clip_end() {
    let plan = call(json!({
        "op": "clipVisual",
        "clip": {
            "startUs": 0,
            "durationUs": CLIP_US,
            "transitionOut": { "kind": "wipe", "durationUs": EDGE_US },
        },
        "outputWidth": 1920,
        "outputHeight": 1080,
        "adjustment": false,
        "effects": true,
        "exporting": false,
    }))
    .expect("visual plan");
    let outgoing = &plan["transitionOut"];
    assert_eq!(outgoing["mode"], json!(3.0));
    assert_eq!(outgoing["durationUs"], json!(EDGE_US));
    assert_eq!(plan["transition"]["mode"], json!(0.0));
    let from = outgoing["rampFromUs"].as_i64().expect("ramp start");
    let to = outgoing["rampToUs"].as_i64().expect("ramp end");
    for time_us in (0..=CLIP_US).step_by(125_000) {
        let ramp = ((time_us - from) as f32 / (to - from) as f32).clamp(0.0, 1.0);
        let software = progress_at(Some(EDGE_US), CLIP_US - time_us);
        assert!(
            (ramp - software).abs() < TOLERANCE,
            "t={time_us}: {ramp} != {software}"
        );
    }
}

fn choose(kind: Value, current_us: i64, clip_us: i64) -> Value {
    call(json!({
        "op": "transitionChoice",
        "kind": kind,
        "currentDurationUs": current_us,
        "clipDurationUs": clip_us,
    }))
    .expect("transition choice")
}

#[test]
fn a_transition_never_shrinks_below_the_minimum_length() {
    assert_eq!(
        choose(json!("crossDissolve"), 1, 4_000_000),
        json!({ "kind": "crossDissolve", "durationUs": 100_000 })
    );
}

#[test]
fn an_edge_transition_takes_the_default_length_and_stops_at_the_clip_end() {
    assert_eq!(
        choose(json!("wipe"), 0, 4_000_000),
        json!({ "kind": "wipe", "durationUs": 500_000 })
    );
    assert_eq!(
        choose(json!("crossDissolve"), 1_000_000, 4_000_000),
        json!({ "kind": "crossDissolve", "durationUs": 1_000_000 })
    );
    assert_eq!(
        choose(json!("wipe"), 9_000_000, 2_000_000),
        json!({ "kind": "wipe", "durationUs": 2_000_000 })
    );
    assert_eq!(choose(Value::Null, 1_000_000, 4_000_000), Value::Null);
}
