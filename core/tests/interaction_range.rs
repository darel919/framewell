use framewell_core::interaction::call;
use framewell_core::model::{Clip, Marker, Project, Track, TrackKind, Us};
use serde_json::{Value, json};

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
