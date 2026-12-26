use framewell_core::model::{
    Clip, ClipKind, FIRST_SEQUENCE_ID, Project, Sequence, TextStyle, Track, Transform,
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

fn title(start_us: i64, duration_us: i64) -> Clip {
    Clip {
        kind: ClipKind::Title,
        text: Some(TextStyle::default()),
        start_us,
        duration_us,
        ..Clip::default()
    }
}

fn covers_with_tail(project: &Project, window_end_us: i64) -> Vec<Value> {
    run(json!({
        "op": "fallbackCovers",
        "project": project,
        "windowStartUs": 0,
        "windowEndUs": window_end_us,
        "withTail": true,
    }))
    .as_array()
    .expect("covers are an array")
    .clone()
}

fn index_at(covers: &[Value], time_us: i64) -> Value {
    let starts: Vec<i64> = covers
        .iter()
        .map(|cover| cover["startUs"].as_i64().expect("cover start"))
        .collect();
    let speeds = vec![1.0; starts.len()];
    run(json!({
        "op": "timelineIndex",
        "timeline": {"startsUs": starts, "speeds": speeds},
        "timeUs": time_us,
    }))
}

#[test]
fn the_playhead_past_the_last_clip_lands_on_black() {
    let project = project_with(vec![track("v1", vec![title(0, 1000)])]);
    let covers = covers_with_tail(&project, 1000);
    assert_eq!(covers[1]["black"], json!(true));
    assert_eq!(index_at(&covers, 999), json!(0));
    assert_eq!(index_at(&covers, 1000), json!(1));
    assert_eq!(index_at(&covers, 5000), json!(1));
}

#[test]
fn a_gap_between_clips_and_the_tail_past_the_end_are_black_on_the_track() {
    let project = project_with(vec![track("v1", vec![title(0, 2000), title(3000, 2000)])]);
    let segments = run(json!({
        "op": "compositeSegments",
        "project": project,
        "trackId": "v1",
        "windowStartUs": 0,
        "windowEndUs": 5000,
        "withTail": true,
    }));
    let segments = segments.as_array().expect("segments are an array");
    assert_eq!(
        segments[1],
        json!({"kind": "gap", "startUs": 2000, "endUs": 3000, "black": true})
    );
    let tail = segments.last().expect("tail segment");
    assert_eq!(tail["startUs"], json!(5000));
    assert_eq!(tail["black"], json!(true));
}

#[test]
fn a_clip_with_an_effect_that_cannot_run_in_fallback_gets_a_span() {
    let faded = Clip {
        transform: Transform {
            opacity: 0.5,
            ..Transform::default()
        },
        ..title(0, 1000)
    };
    let project = project_with(vec![track("v1", vec![faded])]);
    let spans = run(json!({"op": "unavailableSpans", "project": project, "fallbackActive": true}));
    assert_eq!(
        spans,
        json!([{"startUs": 0, "endUs": 1000, "effects": ["opacity"]}])
    );
}

#[test]
fn a_plain_clip_has_no_span_to_label() {
    let project = project_with(vec![track("v1", vec![title(0, 1000)])]);
    assert_eq!(
        run(json!({"op": "unavailableSpans", "project": project, "fallbackActive": true})),
        json!([])
    );
}
