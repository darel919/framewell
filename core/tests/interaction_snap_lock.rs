use framewell_core::interaction::call;
use framewell_core::model::{Clip, Project, Track, TrackKind, Us};
use serde_json::{Value, json};

const SECOND: Us = 1_000_000;
const THRESHOLD_US: Us = 100_000;

fn clip(id: &str, start_us: Us, duration_us: Us) -> Clip {
    Clip {
        id: id.into(),
        start_us,
        duration_us,
        ..Clip::default()
    }
}

fn project_json() -> Value {
    let mut project = Project::default();
    project.sequences[0].tracks = vec![Track {
        id: "v".into(),
        kind: TrackKind::Video,
        clips: vec![clip("a", 0, 2 * SECOND), clip("b", 3 * SECOND, SECOND)],
        ..Track::default()
    }];
    serde_json::to_value(project).expect("project serializes")
}

fn run(request: Value) -> Value {
    call(request).expect("interaction request succeeds")
}

fn begin_move(snapping: bool) {
    run(json!({
        "op": "beginDrag",
        "project": project_json(),
        "clipId": "b",
        "grab": "Body",
        "tool": "Select",
        "selectedIds": ["b"],
        "linked": false,
        "playheadUs": 10 * SECOND,
        "snapping": snapping,
        "thresholdUs": THRESHOLD_US,
    }));
}

fn lock_events(snapping: bool, deltas: &[Us]) -> Vec<bool> {
    begin_move(snapping);
    let events = deltas
        .iter()
        .map(|delta_us| {
            let preview = run(json!({
                "op": "updateDrag",
                "deltaUs": delta_us,
                "hoveredTrackId": null,
            }));
            preview["snapLocked"]
                .as_bool()
                .expect("snapLocked is a bool")
        })
        .collect();
    run(json!({ "op": "cancelDrag" }));
    events
}

#[test]
fn each_lock_ticks_once_and_snapping_off_never_ticks() {
    let drag: [Us; 5] = [-1_050_000, -1_020_000, -1_500_000, -1_010_000, -3_000_000];

    assert_eq!(
        lock_events(true, &drag),
        vec![true, false, false, true, true]
    );
    assert_eq!(lock_events(false, &drag), vec![false; drag.len()]);
}

#[test]
fn a_snap_held_past_the_clamp_does_not_tick_again() {
    assert_eq!(
        lock_events(true, &[-3_000_000, -3_950_000, -3_000_000, -3_950_000]),
        vec![true, false, false, false]
    );
}
