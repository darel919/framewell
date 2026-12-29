use framewell_core::interaction::call;
use framewell_core::model::{Clip, Marker, Project, Track, TrackKind, Us};
use serde_json::{Value, json};
use std::sync::{Mutex, MutexGuard, PoisonError};

static DRAG_SESSION: Mutex<()> = Mutex::new(());

fn clip(id: &str, start_us: Us, duration_us: Us) -> Clip {
    Clip {
        id: id.into(),
        start_us,
        duration_us,
        ..Clip::default()
    }
}

fn linked(id: &str, start_us: Us, duration_us: Us, link: &str) -> Clip {
    Clip {
        link_id: Some(link.into()),
        ..clip(id, start_us, duration_us)
    }
}

fn track(id: &str, kind: TrackKind, clips: Vec<Clip>) -> Track {
    Track {
        id: id.into(),
        kind,
        clips,
        ..Track::default()
    }
}

fn project(tracks: Vec<Track>, markers: Vec<Marker>) -> Value {
    let mut project = Project::default();
    project.sequences[0].tracks = tracks;
    project.sequences[0].markers = markers;
    serde_json::to_value(project).expect("project serializes")
}

fn run(request: Value) -> Value {
    call(request).expect("interaction request succeeds")
}

fn drag_session() -> MutexGuard<'static, ()> {
    DRAG_SESSION.lock().unwrap_or_else(PoisonError::into_inner)
}

fn begin(
    doc: &Value,
    clip_id: &str,
    grab: &str,
    tool: &str,
    snapping: bool,
    threshold_us: Us,
) -> Value {
    run(json!({
        "op": "beginDrag",
        "project": doc,
        "clipId": clip_id,
        "grab": grab,
        "tool": tool,
        "selectedIds": [],
        "linked": true,
        "playheadUs": 9_000_000,
        "snapping": snapping,
        "thresholdUs": threshold_us,
    }))
}

fn drag_to(delta_us: Us) -> Value {
    run(json!({ "op": "updateDrag", "deltaUs": delta_us, "hoveredTrackId": null }))
}

fn frame_start(preview: &Value, clip_id: &str) -> Us {
    preview["frames"]
        .as_array()
        .expect("frames array")
        .iter()
        .find(|frame| frame["clipId"] == clip_id)
        .and_then(|frame| frame["startUs"].as_i64())
        .expect("frame for clip")
}

#[test]
fn snapping_pulls_a_drag_onto_the_nearest_edge_within_threshold() {
    let _session = drag_session();
    let doc = project(
        vec![track(
            "v",
            TrackKind::Video,
            vec![
                clip("moving", 4_800_000, 1_000_000),
                clip("other", 5_000_000, 1_000_000),
            ],
        )],
        vec![],
    );

    let snapped = begin(&doc, "moving", "Body", "Select", true, 300_000);
    assert_eq!(frame_start(&snapped, "moving"), 5_000_000);

    let unsnapped = begin(&doc, "moving", "Body", "Select", true, 100_000);
    assert_eq!(frame_start(&unsnapped, "moving"), 4_800_000);
}

#[test]
fn snapping_ignores_the_moving_clips_own_edges() {
    let _session = drag_session();
    let doc = project(
        vec![track(
            "v",
            TrackKind::Video,
            vec![clip("moving", 1_000_000, 2_000_000)],
        )],
        vec![],
    );

    begin(&doc, "moving", "Body", "Select", true, 100_000);
    let preview = drag_to(50_000);

    assert_eq!(frame_start(&preview, "moving"), 1_050_000);
}

#[test]
fn linked_selection_adds_linked_partners_only_when_enabled() {
    let doc = project(
        vec![
            track(
                "v",
                TrackKind::Video,
                vec![linked("v1", 0, 2_000_000, "pair")],
            ),
            track(
                "a",
                TrackKind::Audio,
                vec![linked("a1", 0, 2_000_000, "pair")],
            ),
        ],
        vec![],
    );

    let linked_ids =
        run(json!({ "op": "expandLinked", "project": doc, "clipIds": ["v1"], "linked": true }));
    assert_eq!(linked_ids, json!(["a1", "v1"]));

    let unlinked_ids =
        run(json!({ "op": "expandLinked", "project": doc, "clipIds": ["v1"], "linked": false }));
    assert_eq!(unlinked_ids, json!(["v1"]));
}

#[test]
fn locked_track_clips_are_not_editable_even_when_linked() {
    let doc = project(
        vec![
            Track {
                locked: true,
                ..track(
                    "v",
                    TrackKind::Video,
                    vec![linked("v1", 0, 2_000_000, "pair")],
                )
            },
            track(
                "a",
                TrackKind::Audio,
                vec![linked("a1", 0, 2_000_000, "pair")],
            ),
        ],
        vec![],
    );

    let editable =
        run(json!({ "op": "expandEditable", "project": doc, "clipIds": ["v1"], "linked": true }));

    assert_eq!(editable, json!(["a1"]));
}

#[test]
fn long_press_replaces_selection_only_for_unselected_clips() {
    let outside = run(json!({ "op": "selectsOnLongPress", "selectedIds": ["a"], "clipId": "b" }));
    let inside =
        run(json!({ "op": "selectsOnLongPress", "selectedIds": ["a", "b"], "clipId": "b" }));

    assert_eq!(outside, json!(true));
    assert_eq!(inside, json!(false));
}
