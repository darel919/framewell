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

fn marker(id: &str, time_us: Us) -> Marker {
    Marker {
        id: id.into(),
        time_us,
        ..Marker::default()
    }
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

#[test]
fn ripple_trim_moves_later_linked_clips_and_markers() {
    let _session = drag_session();
    let doc = project(
        vec![
            track(
                "v",
                TrackKind::Video,
                vec![
                    clip("v1", 0, 2_000_000),
                    linked("v2", 2_000_000, 3_000_000, "pair"),
                ],
            ),
            track(
                "a",
                TrackKind::Audio,
                vec![linked("a2", 2_000_000, 3_000_000, "pair")],
            ),
        ],
        vec![marker("m", 3_000_000)],
    );

    begin(&doc, "v1", "TrimEnd", "Ripple", false, 0);
    drag_to(1_000_000);
    let commands = run(json!({ "op": "finishDrag", "project": doc }));

    assert_eq!(
        commands,
        json!([
            { "op": "trim", "clipId": "v1", "edge": "end", "deltaUs": 1_000_000, "mode": "ripple" },
            { "op": "moveClips", "moves": [{ "clipId": "a2", "trackId": "a", "startUs": 3_000_000 }] },
            { "op": "updateMarker", "marker": { "id": "m", "timeUs": 4_000_000, "name": "", "colorArgb": 0 } },
        ])
    );
}

#[test]
fn ripple_delete_moves_later_linked_clips_on_other_tracks() {
    let doc = project(
        vec![
            track(
                "v",
                TrackKind::Video,
                vec![
                    clip("v1", 0, 2_000_000),
                    linked("v2", 2_000_000, 3_000_000, "pair"),
                ],
            ),
            track(
                "a",
                TrackKind::Audio,
                vec![linked("a2", 2_000_000, 3_000_000, "pair")],
            ),
        ],
        vec![],
    );

    let commands = run(json!({ "op": "rippleDelete", "project": doc, "clipIds": ["v1"] }));

    assert_eq!(
        commands,
        json!([
            { "op": "removeClip", "clipId": "v1", "ripple": true },
            { "op": "moveClips", "moves": [{ "clipId": "a2", "trackId": "a", "startUs": 0 }] },
        ])
    );
}

#[test]
fn ripple_delete_shifts_markers_by_removed_ranges_and_moves_inside_markers_to_the_cut() {
    let doc = project(
        vec![
            track(
                "v",
                TrackKind::Video,
                vec![
                    linked("v1", 0, 2_000_000, "head"),
                    clip("v2", 2_000_000, 3_000_000),
                ],
            ),
            track(
                "a",
                TrackKind::Audio,
                vec![linked("a1", 0, 2_000_000, "head")],
            ),
        ],
        vec![
            marker("inside", 1_000_000),
            marker("after", 3_000_000),
            marker("far", 6_000_000),
        ],
    );

    let commands = run(json!({ "op": "rippleDelete", "project": doc, "clipIds": ["v1", "a1"] }));

    assert_eq!(
        commands,
        json!([
            { "op": "removeClip", "clipId": "v1", "ripple": true },
            { "op": "removeClip", "clipId": "a1", "ripple": true },
            { "op": "updateMarker", "marker": { "id": "inside", "timeUs": 0, "name": "", "colorArgb": 0 } },
            { "op": "updateMarker", "marker": { "id": "after", "timeUs": 1_000_000, "name": "", "colorArgb": 0 } },
            { "op": "updateMarker", "marker": { "id": "far", "timeUs": 4_000_000, "name": "", "colorArgb": 0 } },
        ])
    );
}

#[test]
fn ripple_delete_keeps_linked_clips_on_two_edited_tracks_aligned() {
    let doc = project(
        vec![
            track(
                "v",
                TrackKind::Video,
                vec![
                    clip("v1", 0, 2_000_000),
                    linked("v2", 2_000_000, 3_000_000, "pair"),
                ],
            ),
            track(
                "a",
                TrackKind::Audio,
                vec![
                    clip("a0", 0, 1_000_000),
                    linked("a2", 2_000_000, 3_000_000, "pair"),
                ],
            ),
        ],
        vec![],
    );

    let commands = run(json!({ "op": "rippleDelete", "project": doc, "clipIds": ["v1", "a0"] }));

    assert_eq!(
        commands.as_array().and_then(|items| items.last()),
        Some(
            &json!({ "op": "moveClips", "moves": [{ "clipId": "a2", "trackId": "a", "startUs": 0 }] })
        )
    );
}
