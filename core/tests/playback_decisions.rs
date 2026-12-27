use framewell_core::model::{
    Clip, ClipKind, ColorGrade, FIRST_SEQUENCE_ID, Project, Sequence, TextStyle, Track, Transition,
};
use framewell_core::playback::call;
use serde_json::{Value, json};

fn run(request: Value) -> Value {
    call(request).expect("playback request succeeds")
}

fn project_with(tracks: Vec<Track>) -> Project {
    Project {
        sequences: vec![Sequence {
            id: FIRST_SEQUENCE_ID.into(),
            tracks,
            ..Sequence::default()
        }],
        ..Project::default()
    }
}

fn track(id: &str, clips: Vec<Clip>) -> Track {
    Track {
        id: id.into(),
        clips,
        ..Track::default()
    }
}

fn clip(start_us: i64, duration_us: i64) -> Clip {
    Clip {
        start_us,
        duration_us,
        ..Clip::default()
    }
}

fn title(start_us: i64, duration_us: i64) -> Clip {
    Clip {
        kind: ClipKind::Title,
        text: Some(TextStyle::default()),
        ..clip(start_us, duration_us)
    }
}

fn graded() -> Clip {
    Clip {
        color: ColorGrade {
            saturation: 1.2,
            ..ColorGrade::default()
        },
        ..clip(0, 1000)
    }
}

fn frame_timing(frame_times_ms: &[i64], preview_fps: f64) -> Value {
    run(json!({"op": "frameTiming", "frameTimesMs": frame_times_ms, "previewFps": preview_fps}))
}

fn below_timeline(realtime_fps: f64, timeline_fps: f64) -> bool {
    run(json!({"op": "belowTimeline", "realtimeFps": realtime_fps, "timelineFps": timeline_fps}))
        .as_bool()
        .expect("boolean reply")
}

#[test]
fn steady_preview_cadence_drops_nothing_and_only_the_timeline_comparison_flags() {
    let frames: Vec<i64> = (0..30i64).map(|index| index * 1000 / 30).collect();
    let timing = frame_timing(&frames, 30.0);
    assert_eq!(timing["droppedFrames"], json!(0));
    let realtime = timing["realtimeFps"].as_f64().expect("realtime fps");
    assert!((realtime - 30.0).abs() < 0.1);
    assert!(below_timeline(realtime, 60.0));
    assert!(!below_timeline(realtime, 30.0));
}

#[test]
fn a_stall_longer_than_a_frame_counts_every_missed_frame() {
    let timing = frame_timing(&[0, 33, 67, 200], 30.0);
    assert_eq!(timing["droppedFrames"], json!(3));
}

fn unavailable(clip: &Clip, fallback_active: bool, above: &[Clip]) -> Value {
    run(json!({
        "op": "unavailableEffects",
        "clip": clip,
        "fallbackActive": fallback_active,
        "adjustmentLayersAbove": above,
    }))
}

#[test]
fn an_active_fallback_reports_every_effect_the_clip_uses() {
    let layered = Clip {
        transition_in: Some(Transition {
            duration_us: 500_000,
            ..Transition::default()
        }),
        ..graded()
    };
    assert_eq!(
        unavailable(&layered, true, &[]),
        json!(["grade", "transition"])
    );
}

#[test]
fn nothing_is_reported_when_fallback_is_off_or_the_clip_is_plain() {
    assert_eq!(unavailable(&graded(), false, &[]), json!([]));
    assert_eq!(unavailable(&clip(0, 1000), true, &[]), json!([]));
}

#[test]
fn adjustment_layers_above_add_their_effects() {
    assert_eq!(
        unavailable(&clip(0, 1000), true, &[graded()]),
        json!(["grade"])
    );
}

#[test]
fn a_fault_reason_is_the_message_or_the_failure_kind_when_the_message_is_blank() {
    let clip = Clip {
        id: "reason-clip".into(),
        ..clip(0, 1000)
    };
    let reason = |stage: &str, message: Value| {
        run(json!({
            "op": "recordFault",
            "clip": clip,
            "stage": stage,
            "message": message,
            "kind": "IllegalStateException",
        }))
    };
    assert_eq!(
        reason("shader", json!("Shader failed to compile")),
        json!("Shader failed to compile")
    );
    assert_eq!(reason("blank", json!("  ")), json!("IllegalStateException"));
    assert_eq!(
        reason("missing", Value::Null),
        json!("IllegalStateException")
    );
}

fn overlay(project: &Project, inserted: &Clip) -> Value {
    run(json!({
        "op": "overlayTrack",
        "project": project,
        "clip": inserted,
        "selectedTrackId": null,
    }))
}

#[test]
fn an_overlay_goes_to_the_first_free_unlocked_video_track_above_the_occupied_ones() {
    let project = project_with(vec![
        track("v1", vec![clip(0, 1000)]),
        track("v2", Vec::new()),
        Track {
            locked: true,
            ..track("v3", Vec::new())
        },
    ]);
    assert_eq!(overlay(&project, &clip(500, 100)), json!(1));
}

#[test]
fn an_overlay_has_no_track_when_every_track_above_the_overlap_is_locked() {
    let project = project_with(vec![
        track("v1", vec![clip(0, 1000)]),
        Track {
            locked: true,
            ..track("v2", Vec::new())
        },
    ]);
    assert_eq!(overlay(&project, &clip(500, 100)), Value::Null);
}

fn covers(project: &Project, window_end_us: i64) -> Value {
    run(json!({
        "op": "fallbackCovers",
        "project": project,
        "windowStartUs": 0,
        "windowEndUs": window_end_us,
    }))
}

#[test]
fn fallback_shows_the_topmost_picture_for_each_interval() {
    let project = project_with(vec![
        track("bottom", vec![title(0, 1000)]),
        track("top", vec![title(400, 200)]),
    ]);
    assert_eq!(
        covers(&project, 1000),
        json!([
            {"trackIndex": 0, "kind": "title", "startUs": 0, "endUs": 400, "clipIndex": 0},
            {"trackIndex": 1, "hiddenLayerCount": 1, "kind": "title", "startUs": 400, "endUs": 600, "clipIndex": 0},
            {"trackIndex": 0, "kind": "title", "startUs": 600, "endUs": 1000, "clipIndex": 0},
        ])
    );
}

#[test]
fn an_interval_with_no_visible_video_is_black() {
    let project = project_with(vec![track("empty", Vec::new())]);
    assert_eq!(
        covers(&project, 1000),
        json!([
            {"trackIndex": null, "kind": "gap", "startUs": 0, "endUs": 1000, "black": true},
        ])
    );
}
