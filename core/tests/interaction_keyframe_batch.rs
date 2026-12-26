use framewell_core::edit::{Command, History, Scope, TimelineEdit, apply};
use framewell_core::interaction::call;
use framewell_core::model::{
    Clip, Easing, FIRST_SEQUENCE_ID, Keyframe, Media, MediaKind, Project, Track, TrackKind,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const PROPERTY: &str = "scale";

fn key(time_us: i64, value: f32) -> Keyframe {
    Keyframe {
        time_us,
        value,
        out_x: 1.0 / 3.0,
        out_y: 1.0 / 3.0,
        in_x: 2.0 / 3.0,
        in_y: 2.0 / 3.0,
        ..Keyframe::default()
    }
}

fn keyed_clip() -> Clip {
    let keys = vec![key(0, 0.0), key(1_000_000, 1.0), key(2_000_000, 2.0)];
    Clip {
        id: "c".into(),
        media_id: Some("m".into()),
        duration_us: 2_000_000,
        keyframes: BTreeMap::from([(PROPERTY.to_string(), keys)]),
        ..Clip::default()
    }
}

fn project_with(clip: Clip) -> Project {
    let mut project = Project {
        media: vec![Media {
            id: "m".into(),
            name: "m".into(),
            kind: MediaKind::Video,
            duration_us: 4_000_000,
            ..Media::default()
        }],
        ..Default::default()
    };
    project.sequences[0].tracks = vec![Track {
        id: "v".into(),
        kind: TrackKind::Video,
        clips: vec![clip],
        ..Track::default()
    }];
    project
}

fn ease_edits(clip: &Clip, indices: &[usize], ease: Value) -> Vec<TimelineEdit> {
    let reply = call(json!({
        "op": "applyEase",
        "clip": serde_json::to_value(clip).expect("clip serializes"),
        "property": PROPERTY,
        "indices": indices,
        "ease": ease,
    }))
    .expect("ease request succeeds");
    serde_json::from_value(reply).expect("reply lists timeline edits")
}

#[test]
fn preset_on_a_selection_is_one_edit_and_one_undo_restores_every_key() {
    let mut project = project_with(keyed_clip());
    let before = project.clone();
    let edits = ease_edits(&keyed_clip(), &[0, 1, 2], json!("EaseIn"));
    assert_eq!(edits.len(), 1);

    let mut history = History::new(4);
    history.record(Scope::Sequence(FIRST_SEQUENCE_ID.into()), before.clone());
    for edit in edits {
        apply(&mut project, Command::timeline(FIRST_SEQUENCE_ID, edit)).expect("edit applies");
    }

    let keys = &project.sequences[0].tracks[0].clips[0].keyframes[PROPERTY];
    assert_eq!((keys[0].out_x, keys[0].out_y), (0.42, 0.0));
    assert_eq!((keys[1].out_x, keys[1].out_y), (0.42, 0.0));
    assert_eq!((keys[1].in_x, keys[1].in_y), (1.0, 1.0));
    assert_eq!((keys[2].in_x, keys[2].in_y), (1.0, 1.0));

    let step = history
        .prepare_undo(&project, FIRST_SEQUENCE_ID)
        .expect("undo prepares")
        .expect("the preset is one undo step");
    project = history.commit(step);
    assert_eq!(project.sequences[0].tracks, before.sequences[0].tracks);
}

#[test]
fn hold_preset_holds_each_selected_segment_and_keeps_the_handles() {
    let edits = ease_edits(&keyed_clip(), &[0, 1], json!("Hold"));
    let [TimelineEdit::UpdateClip { clip }] = edits.as_slice() else {
        panic!("hold is one clip update");
    };
    let keys = &clip.keyframes[PROPERTY];
    assert_eq!(keys[0].out_easing, Easing::Hold);
    assert_eq!(keys[1].out_easing, Easing::Hold);
    assert_eq!(keys[2].out_easing, Easing::Bezier);
    assert_eq!((keys[0].out_x, keys[0].out_y), (1.0 / 3.0, 1.0 / 3.0));
}

#[test]
fn selecting_only_the_last_key_changes_nothing() {
    assert!(ease_edits(&keyed_clip(), &[2], json!("EaseIn")).is_empty());
}
