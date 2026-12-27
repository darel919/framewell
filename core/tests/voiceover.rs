use framewell_core::edit::{Command, History, TimelineEdit, apply};
use framewell_core::model::{Clip, FIRST_SEQUENCE_ID, Media, Project, TrackRole, validate};

fn record(clip_id: Option<String>, measured_us: Option<i64>) -> TimelineEdit {
    TimelineEdit::RecordVoiceover {
        clip_id,
        anchor_us: 100_000,
        measured_us,
        estimated_us: 15_000,
        track_name: "Narration".into(),
        media: Box::new(Media {
            uri: "file:///voiceover/take.wav".into(),
            name: "Take".into(),
            size_bytes: 96_044,
            ..Media::default()
        }),
    }
}

fn edit(project: &mut Project, history: &mut History, edit: TimelineEdit) {
    let command = Command::timeline(FIRST_SEQUENCE_ID, edit);
    let scope = command.undo_scope().expect("voiceover edits are undoable");
    let before = project.clone();
    apply(project, command).expect("apply voiceover edit");
    history.record(scope, before);
}

fn clip(project: &Project) -> &Clip {
    &project.sequences[0].tracks[0].clips[0]
}

#[test]
fn saves_take_choices_and_undoes_their_deletion() {
    let mut project = Project::default();
    let mut history = History::new(10);
    edit(&mut project, &mut history, record(None, Some(20_000)));
    let id = clip(&project).id.clone();
    let first = clip(&project).media_id.clone().expect("first take");
    assert_eq!(project.sequences[0].tracks[0].role, TrackRole::Narration);
    assert_eq!(clip(&project).start_us, 80_000);

    edit(&mut project, &mut history, record(Some(id.clone()), None));
    let second = project.media[1].id.clone();
    assert_eq!(clip(&project).media_id.as_ref(), Some(&first));
    edit(
        &mut project,
        &mut history,
        TimelineEdit::SelectVoiceoverTake {
            clip_id: id.clone(),
            media_id: second.clone(),
        },
    );
    assert_eq!(clip(&project).start_us, 85_000);
    let saved = serde_json::to_string(&project).expect("save project");
    let loaded: Project = serde_json::from_str(&saved).expect("reopen project");
    assert_eq!(loaded, project);
    assert_eq!(validate(&loaded), Ok(()));

    edit(
        &mut project,
        &mut history,
        TimelineEdit::DeleteVoiceoverTake {
            clip_id: id,
            media_id: second,
        },
    );
    assert_eq!(clip(&project).media_id.as_ref(), Some(&first));
    assert_eq!(project.media.len(), 1);
    let undo = history
        .prepare_undo(&project, FIRST_SEQUENCE_ID)
        .expect("prepare undo")
        .expect("undo");
    let restored = history.commit(undo);
    assert_eq!(clip(&restored), clip(&loaded));
    assert_eq!(restored.media, loaded.media);
    let redo = history
        .prepare_redo(&restored, FIRST_SEQUENCE_ID)
        .expect("prepare redo")
        .expect("redo");
    assert_eq!(history.commit(redo).media.len(), 1);
}

#[test]
fn old_clips_have_no_takes_and_empty_recordings_leave_the_project_unchanged() {
    let old: Clip =
        serde_json::from_str(r#"{"id":"old","startUs":0,"durationUs":100000}"#).expect("old clip");
    assert!(old.voiceover.is_none());
    assert!(
        serde_json::to_value(old)
            .expect("serialize old clip")
            .get("voiceover")
            .is_none()
    );

    let mut project = Project::default();
    let before = project.clone();
    let mut command = record(None, Some(20_000));
    if let TimelineEdit::RecordVoiceover { media, .. } = &mut command {
        media.size_bytes = 44;
    }
    assert!(apply(&mut project, Command::timeline(FIRST_SEQUENCE_ID, command)).is_err());
    assert_eq!(project, before);
}
