use framewell_core::compositor::Frame;
use framewell_core::model::{ColourIntent, Media, Project, Us};
use framewell_core::render::Lut3d;
use framewell_core::render::output::active_sequence;
use framewell_core::render::software::{
    ComparisonMode, ComparisonRequest, FrameSource, compare_master_change, proposed_master,
};
use serde_json::{Value, json};

struct Solid;

impl FrameSource for Solid {
    fn frame(&self, _media: &Media, _source_time_us: Us) -> Result<Frame, String> {
        Ok(Frame::from_fn(4, 4, |_, _| [0.5, 0.5, 0.5, 1.0]))
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String> {
        Err(format!("no LUT source for {path}"))
    }
}

fn project(policy: Value) -> Project {
    serde_json::from_value(json!({
        "activeSequenceId": "seq",
        "media": [{"id": "a", "uri": "a.mp4", "kind": "video"}],
        "sequences": [{
            "id": "seq", "name": "Main", "fpsNum": 30, "fpsDen": 1,
            "width": 4, "height": 4, "colourPolicy": policy,
            "tracks": [{"id": "v1", "kind": "video", "clips": [{
                "id": "c", "mediaId": "a", "startUs": 0,
                "durationUs": 1_000_000, "sourceInUs": 0
            }]}]
        }]
    }))
    .expect("project fixture")
}

#[test]
fn a_legacy_sequence_previews_its_upgrade_without_changing_the_saved_project() {
    let saved = project(json!({"legacy": true}));
    let before = serde_json::to_value(&saved).expect("project encodes");
    let proposed = proposed_master(&saved, ColourIntent::Rec709).expect("explicit master");
    let request = ComparisonRequest {
        intent: ColourIntent::Rec709,
        mode: ComparisonMode::SideBySide,
        divider: 0.5,
    };
    let comparison =
        compare_master_change(&saved, &proposed, 0, &Solid, &Solid, &request).expect("preview");
    assert_eq!(comparison.picture_pixels, 16);
    assert_eq!(
        (comparison.frame.width(), comparison.frame.height()),
        (8, 4)
    );
    assert!(comparison.changed_pixels <= 16);
    assert_eq!(
        serde_json::to_value(&saved).expect("project encodes"),
        before
    );
    let upgraded = active_sequence(&proposed).expect("upgraded sequence");
    assert_eq!(upgraded.colour_policy.master(), Some(ColourIntent::Rec709));
}

#[test]
fn the_upgrade_refuses_an_automatic_master_for_a_legacy_sequence() {
    let legacy = project(json!({"legacy": true}));
    assert!(proposed_master(&legacy, ColourIntent::Automatic).is_err());
}
