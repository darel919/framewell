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

fn cut_fixture() -> Value {
    project(
        vec![
            track(
                "v",
                TrackKind::Video,
                vec![
                    clip("v1", 0, 2_000_000),
                    linked("v2", 2_000_000, 3_000_000, "pair"),
                    clip("v3", 6_000_000, 2_000_000),
                ],
            ),
            track(
                "a",
                TrackKind::Audio,
                vec![
                    linked("a2", 2_000_000, 3_000_000, "pair"),
                    clip("a0", 6_000_000, 2_000_000),
                ],
            ),
        ],
        vec![
            marker("m1", 500_000),
            marker("m2", 2_500_000),
            marker("m3", 6_000_000),
        ],
    )
}

#[test]
fn range_delete_cuts_every_unlocked_track_and_keeps_linked_clips_aligned() {
    let doc = cut_fixture();
    let plan = run(
        json!({ "op": "rangeDelete", "project": doc, "startUs": 1_000_000, "endUs": 3_000_000 }),
    );

    assert_eq!(plan["status"], "ready");
    assert_eq!(
        plan["commands"],
        json!([
            { "op": "trim", "clipId": "v1", "edge": "end", "deltaUs": -1_000_000, "mode": "normal" },
            { "op": "trim", "clipId": "v2", "edge": "start", "deltaUs": 1_000_000, "mode": "normal" },
            { "op": "trim", "clipId": "a2", "edge": "start", "deltaUs": 1_000_000, "mode": "normal" },
            { "op": "moveClips", "moves": [
                { "clipId": "v2", "trackId": "v", "startUs": 1_000_000 },
                { "clipId": "v3", "trackId": "v", "startUs": 4_000_000 },
                { "clipId": "a2", "trackId": "a", "startUs": 1_000_000 },
                { "clipId": "a0", "trackId": "a", "startUs": 4_000_000 },
            ] },
            { "op": "updateMarker", "marker": { "id": "m2", "timeUs": 1_000_000, "name": "", "colorArgb": 0 } },
            { "op": "updateMarker", "marker": { "id": "m3", "timeUs": 4_000_000, "name": "", "colorArgb": 0 } },
        ])
    );
}

#[test]
fn range_delete_splits_and_ripple_trims_a_clip_spanning_the_whole_range() {
    let doc = project(
        vec![track(
            "v",
            TrackKind::Video,
            vec![clip("s", 0, 5_000_000), clip("f", 6_000_000, 2_000_000)],
        )],
        vec![],
    );

    let plan = run(
        json!({ "op": "rangeDelete", "project": doc, "startUs": 1_000_000, "endUs": 3_000_000 }),
    );

    assert_eq!(
        plan,
        json!({
            "status": "ready",
            "commands": [
                { "op": "split", "clipId": "s", "atUs": 3_000_000 },
                { "op": "trim", "clipId": "s", "edge": "end", "deltaUs": -2_000_000, "mode": "ripple" },
            ],
        })
    );
}

#[test]
fn range_delete_refuses_when_a_linked_clip_sits_on_a_locked_track() {
    let doc = project(
        vec![
            track(
                "v",
                TrackKind::Video,
                vec![linked("v1", 0, 2_000_000, "pair")],
            ),
            Track {
                locked: true,
                ..track(
                    "a",
                    TrackKind::Audio,
                    vec![linked("a1", 0, 2_000_000, "pair")],
                )
            },
        ],
        vec![],
    );

    let plan = run(
        json!({ "op": "rangeDelete", "project": doc, "startUs": 1_000_000, "endUs": 3_000_000 }),
    );

    assert_eq!(plan, json!({ "status": "refused", "reason": "LockedLink" }));
}
