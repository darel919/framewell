use framewell_core::edit::{Command, EditError, History, Scope, TimelineEdit, apply};
use framewell_core::model::{
    Clip, ClipKind, FIRST_SEQUENCE_ID, GradeMask, MaskShape, Media, MediaKind, Project, Sequence,
    Track, TrackKind,
};
use serde_json::{Value, json};

fn project() -> Project {
    Project {
        sequences: vec![Sequence {
            id: FIRST_SEQUENCE_ID.into(),
            tracks: vec![Track {
                id: "v1".into(),
                kind: TrackKind::Video,
                clips: vec![Clip {
                    id: "c1".into(),
                    kind: ClipKind::Media,
                    media_id: Some("m1".into()),
                    duration_us: 4_000_000,
                    ..Clip::default()
                }],
                ..Track::default()
            }],
            ..Sequence::default()
        }],
        media: vec![Media {
            id: "m1".into(),
            kind: MediaKind::Video,
            duration_us: 10_000_000,
            ..Media::default()
        }],
        ..Project::default()
    }
}

fn update_with(project: &Project, mask: GradeMask) -> Command {
    let mut clip = project.sequences[0].tracks[0].clips[0].clone();
    clip.mask = Some(mask);
    Command::timeline(FIRST_SEQUENCE_ID, TimelineEdit::UpdateClip { clip })
}

fn wire(clip: &Clip) -> Value {
    let text = serde_json::to_string(clip).expect("clip encodes");
    serde_json::from_str(&text).expect("encoded clip is JSON")
}

#[test]
fn clip_without_a_mask_key_loads_as_none_and_encodes_an_explicit_null() {
    let legacy: Clip = serde_json::from_value(json!({
        "id": "c1",
        "kind": "media",
        "mediaId": "m1",
        "durationUs": 1000
    }))
    .expect("legacy clip decodes");

    assert_eq!(legacy.mask, None);
    assert_eq!(wire(&legacy)["mask"], Value::Null);
}

#[test]
fn mask_round_trips_through_the_wire_format() {
    let mask = GradeMask {
        shape: MaskShape::Ellipse,
        center_x: 0.25,
        center_y: 0.75,
        width: 0.5,
        height: 0.4,
        rotation: -30.0,
        feather: 0.2,
        invert: true,
    };
    let clip = Clip {
        mask: Some(mask),
        ..Clip::default()
    };

    let encoded = wire(&clip);

    assert_eq!(
        encoded["mask"],
        json!({
            "shape": "ellipse",
            "centerX": 0.25,
            "centerY": 0.75,
            "width": 0.5,
            "height": 0.4,
            "rotation": -30.0,
            "feather": 0.2,
            "invert": true
        })
    );
    let decoded: Clip = serde_json::from_value(encoded).expect("clip decodes");
    assert_eq!(decoded.mask, Some(mask));
}

#[test]
fn out_of_range_masks_are_rejected_and_leave_the_project_unchanged() {
    let mut project = project();
    let before = project.clone();
    let invalid = [
        GradeMask {
            center_x: 1.5,
            ..GradeMask::default()
        },
        GradeMask {
            width: 0.0,
            ..GradeMask::default()
        },
        GradeMask {
            feather: -0.1,
            ..GradeMask::default()
        },
        GradeMask {
            rotation: 200.0,
            ..GradeMask::default()
        },
    ];

    for mask in invalid {
        let command = update_with(&project, mask);
        let result = apply(&mut project, command);
        assert!(
            matches!(result, Err(EditError::Invalid(_))),
            "{mask:?} should be rejected, got {result:?}"
        );
        assert_eq!(project, before);
    }
}

#[test]
fn setting_a_mask_through_update_clip_is_undoable() {
    let mut project = project();
    let before = project.clone();
    let mut history = History::new(4);
    let mask = GradeMask {
        shape: MaskShape::Ellipse,
        ..GradeMask::default()
    };

    let command = update_with(&project, mask);
    history.record(Scope::Sequence(FIRST_SEQUENCE_ID.into()), before.clone());
    apply(&mut project, command).expect("mask applies");
    assert_eq!(project.sequences[0].tracks[0].clips[0].mask, Some(mask));

    let step = history
        .prepare_undo(&project, FIRST_SEQUENCE_ID)
        .expect("undo prepares")
        .expect("a step to undo");
    project = history.commit(step);
    let mut expected = before;
    expected.sequences[0].revision = project.sequences[0].revision;
    assert_eq!(project, expected);
}
