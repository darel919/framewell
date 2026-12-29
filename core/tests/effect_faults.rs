use framewell_core::model::{
    Clip, ClipKind, ColorGrade, FIRST_SEQUENCE_ID, Project, Sequence, TextStyle, Track,
};
use framewell_core::playback::call;
use serde_json::{Value, json};

fn run(request: Value) -> Value {
    call(request).expect("playback request succeeds")
}

fn graded(id: &str, duration_us: i64) -> Clip {
    Clip {
        id: id.into(),
        kind: ClipKind::Title,
        text: Some(TextStyle::default()),
        color: ColorGrade {
            saturation: 1.2,
            ..ColorGrade::default()
        },
        duration_us,
        ..Clip::default()
    }
}

fn project_with(clip: Clip) -> Project {
    Project {
        sequences: vec![Sequence {
            id: FIRST_SEQUENCE_ID.into(),
            tracks: vec![Track {
                id: "v1".into(),
                clips: vec![clip],
                ..Track::default()
            }],
            ..Sequence::default()
        }],
        ..Project::default()
    }
}

fn record(clip: &Clip, stage: &str, message: &str) -> Value {
    run(json!({
        "op": "recordFault",
        "clip": clip,
        "stage": stage,
        "message": message,
        "kind": "IllegalStateException",
    }))
}

fn faulted_stages(clip: &Clip) -> Value {
    run(json!({"op": "faultedStages", "clip": clip}))
}

fn spans(project: &Project, fallback_active: bool) -> Value {
    run(json!({
        "op": "unavailableSpans",
        "project": project,
        "fallbackActive": fallback_active,
    }))
}

#[test]
fn a_fault_is_reported_once_and_labels_its_clip_without_fallback() {
    let clip = graded("fault-once", 1000);
    assert_eq!(
        record(&clip, "clipVisual", "Shader failed"),
        json!("Shader failed")
    );
    assert_eq!(record(&clip, "clipVisual", "Later failure"), Value::Null);
    assert_eq!(faulted_stages(&clip), json!(["clipVisual"]));
    assert_eq!(
        spans(&project_with(clip), false),
        json!([{"startUs": 0, "endUs": 1000, "effects": ["grade"]}])
    );
}

#[test]
fn a_fault_is_cleared_when_its_clip_changes() {
    let clip = graded("fault-edited", 1000);
    record(&clip, "clipVisual", "Shader failed");
    assert_eq!(faulted_stages(&clip), json!(["clipVisual"]));
    let edited = Clip {
        duration_us: 2000,
        ..clip.clone()
    };
    assert_eq!(faulted_stages(&edited), json!([]));
    assert_eq!(spans(&project_with(edited), false), json!([]));
}
