use framewell_core::model::{
    BlendMode, Clip, ClipKind, FIRST_SEQUENCE_ID, Project, Sequence, TextStyle, Track, Transform,
};
use framewell_core::playback::call;
use serde_json::{Value, json};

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

/// A title clip. Media clips need a media entry, and titles are enough to exercise the stack.
fn clip(start_us: i64, duration_us: i64, blend_mode: BlendMode, opacity: f32) -> Clip {
    Clip {
        kind: ClipKind::Title,
        text: Some(TextStyle::default()),
        start_us,
        duration_us,
        blend_mode,
        transform: Transform {
            opacity,
            ..Transform::default()
        },
        ..Clip::default()
    }
}

fn stack(project: &Project, window_end_us: i64) -> Value {
    call(json!({
        "op": "layerStack",
        "project": project,
        "windowStartUs": 0,
        "windowEndUs": window_end_us,
    }))
    .expect("layer stack request succeeds")
}

#[test]
fn overlapping_tracks_stack_bottom_first_with_each_clips_blend_and_opacity() {
    let project = project_with(vec![
        track("bottom", vec![clip(0, 1000, BlendMode::Normal, 1.0)]),
        track("top", vec![clip(0, 1000, BlendMode::Multiply, 0.5)]),
    ]);
    assert_eq!(
        stack(&project, 1000),
        json!([{
            "startUs": 0,
            "endUs": 1000,
            "layers": [
                {"trackIndex": 0, "clipIndex": 0, "opacity": 1.0, "blend": "normal"},
                {"trackIndex": 1, "clipIndex": 0, "opacity": 0.5, "blend": "multiply"},
            ],
        }])
    );
}

#[test]
fn an_interval_with_no_picture_has_an_empty_stack() {
    let project = project_with(vec![track(
        "only",
        vec![clip(0, 500, BlendMode::Normal, 1.0)],
    )]);
    assert_eq!(
        stack(&project, 1000),
        json!([
            {"startUs": 0, "endUs": 500, "layers": [
                {"trackIndex": 0, "clipIndex": 0, "opacity": 1.0, "blend": "normal"},
            ]},
            {"startUs": 500, "endUs": 1000, "layers": []},
        ])
    );
}

#[test]
fn a_layer_is_listed_only_for_the_interval_it_covers() {
    let project = project_with(vec![
        track("bottom", vec![clip(0, 1000, BlendMode::Normal, 1.0)]),
        track("top", vec![clip(400, 200, BlendMode::Screen, 1.0)]),
    ]);
    let intervals = stack(&project, 1000);
    let layers_per_interval: Vec<usize> = intervals
        .as_array()
        .unwrap()
        .iter()
        .map(|interval| interval["layers"].as_array().unwrap().len())
        .collect();
    assert_eq!(layers_per_interval, vec![1, 2, 1]);
}
