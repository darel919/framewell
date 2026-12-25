use framewell_core::edit::{Command, Edge, History, Scope, TimelineEdit, TrimMode, apply};
use framewell_core::model::{
    Clip, ClipKind, FIRST_SEQUENCE_ID, Media, MediaKind, Project, Sequence, Track, TrackKind,
};

fn video_media() -> Media {
    Media {
        id: "m1".into(),
        name: "clip.mp4".into(),
        kind: MediaKind::Video,
        duration_us: 10_000_000,
        ..Media::default()
    }
}

fn video_clip(id: &str, start_us: i64) -> Clip {
    Clip {
        id: id.into(),
        kind: ClipKind::Media,
        media_id: Some("m1".into()),
        start_us,
        duration_us: 1_000,
        ..Clip::default()
    }
}

fn two_clips() -> Project {
    Project {
        sequences: vec![Sequence {
            id: FIRST_SEQUENCE_ID.into(),
            tracks: vec![Track {
                id: "v1".into(),
                kind: TrackKind::Video,
                clips: vec![video_clip("a", 0), video_clip("b", 1_000)],
                ..Track::default()
            }],
            ..Sequence::default()
        }],
        media: vec![video_media()],
        ..Project::default()
    }
}

fn without_revisions(project: &Project) -> Project {
    let mut content = project.clone();
    for sequence in &mut content.sequences {
        sequence.revision = 0;
    }
    content
}

#[test]
fn ripple_roll_and_slip_undo_restore_the_exact_prior_state() {
    let edits = [
        TimelineEdit::Trim {
            clip_id: "a".into(),
            edge: Edge::End,
            delta_us: 500,
            mode: TrimMode::Ripple,
        },
        TimelineEdit::Trim {
            clip_id: "a".into(),
            edge: Edge::End,
            delta_us: 200,
            mode: TrimMode::Roll,
        },
        TimelineEdit::Slip {
            clip_id: "a".into(),
            delta_us: 300,
        },
    ];

    for edit in edits {
        let mut project = two_clips();
        let before = project.clone();
        let mut history = History::new(4);
        history.record(Scope::Sequence(FIRST_SEQUENCE_ID.into()), project.clone());

        apply(&mut project, Command::timeline(FIRST_SEQUENCE_ID, edit)).unwrap();
        assert_ne!(without_revisions(&project), without_revisions(&before));

        assert!(undo(&mut history, &mut project));
        assert_eq!(without_revisions(&project), without_revisions(&before));
    }
}

fn undo(history: &mut History, project: &mut Project) -> bool {
    match history
        .prepare_undo(project, FIRST_SEQUENCE_ID)
        .expect("undo prepares")
    {
        Some(step) => {
            *project = history.commit(step);
            true
        }
        None => false,
    }
}
