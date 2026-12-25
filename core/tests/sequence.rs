use framewell_core::edit::{Command, EditError, History, ProjectEdit, Scope, TimelineEdit, apply};
use framewell_core::model::{
    Clip, ClipKind, FIRST_SEQUENCE_ID, Media, Project, Sequence, Track, TrackKind,
};

fn project() -> Project {
    let mut project = Project {
        media: vec![Media {
            id: "m1".into(),
            duration_us: 1_000,
            ..Media::default()
        }],
        ..Project::default()
    };
    project.sequences[0].tracks = vec![Track {
        id: "v1".into(),
        kind: TrackKind::Video,
        clips: vec![Clip {
            id: "c1".into(),
            kind: ClipKind::Media,
            media_id: Some("m1".into()),
            duration_us: 1_000,
            ..Clip::default()
        }],
        ..Track::default()
    }];
    project
}

fn add_portrait_sequence(project: &mut Project) -> String {
    apply(
        project,
        Command::Project(ProjectEdit::AddSequence {
            name: "Portrait".into(),
            fps_num: 25,
            fps_den: 1,
            width: 1080,
            height: 1920,
        }),
    )
    .unwrap();
    project.active_sequence_id.clone()
}

fn undo(history: &mut History, project: &mut Project, sequence_id: &str) -> bool {
    match history
        .prepare_undo(project, sequence_id)
        .expect("undo prepares")
    {
        Some(step) => {
            *project = history.commit(step);
            true
        }
        None => false,
    }
}

fn sequence<'a>(project: &'a Project, id: &str) -> &'a Sequence {
    project.sequence(id).expect("sequence exists")
}

#[test]
fn sequences_keep_their_own_format_and_clips() {
    let mut project = project();
    let portrait = add_portrait_sequence(&mut project);

    assert_eq!(project.active_sequence_id, portrait);
    let added = sequence(&project, &portrait);
    assert_eq!((added.width, added.height), (1080, 1920));
    assert!(added.tracks.iter().all(|t| t.clips.is_empty()));

    apply(
        &mut project,
        Command::Project(ProjectEdit::SwitchSequence {
            sequence_id: FIRST_SEQUENCE_ID.into(),
        }),
    )
    .unwrap();
    let main = sequence(&project, FIRST_SEQUENCE_ID);
    assert_eq!((main.width, main.height), (1920, 1080));
    assert_eq!(main.tracks[0].clips[0].id, "c1");
}

#[test]
fn media_in_use_by_a_sequence_cannot_be_removed() {
    let mut project = project();
    let remove_media = Command::Project(ProjectEdit::RemoveMedia {
        media_id: "m1".into(),
    });
    assert!(apply(&mut project, remove_media).is_err());
}

#[test]
fn the_last_sequence_cannot_be_removed() {
    let mut project = project();
    let remove = Command::Project(ProjectEdit::RemoveSequence {
        sequence_id: FIRST_SEQUENCE_ID.into(),
    });
    assert!(apply(&mut project, remove).is_err());
}

#[test]
fn timeline_commands_for_an_unknown_sequence_are_rejected_without_touching_the_active_one() {
    let mut project = project();
    let before = project.clone();
    let result = apply(
        &mut project,
        Command::timeline(
            "missing",
            TimelineEdit::AddTrack {
                id: String::new(),
                kind: TrackKind::Video,
                name: "V2".into(),
            },
        ),
    );

    assert_eq!(
        result,
        Err(EditError::NotFound {
            entity: "sequence",
            id: "missing".into(),
        })
    );
    assert_eq!(project, before);
}

#[test]
fn timeline_commands_for_a_removed_sequence_are_rejected() {
    let mut project = project();
    let stale = add_portrait_sequence(&mut project);
    apply(
        &mut project,
        Command::Project(ProjectEdit::RemoveSequence {
            sequence_id: stale.clone(),
        }),
    )
    .unwrap();
    let before = project.clone();

    let result = apply(
        &mut project,
        Command::timeline(
            stale.clone(),
            TimelineEdit::SetSequenceRaster {
                width: 640,
                height: 480,
            },
        ),
    );

    assert_eq!(
        result,
        Err(EditError::NotFound {
            entity: "sequence",
            id: stale,
        })
    );
    assert_eq!(project, before);
}

#[test]
fn undoing_one_sequence_leaves_another_sequence_untouched() {
    let mut project = project();
    let main = FIRST_SEQUENCE_ID.to_owned();
    let portrait = add_portrait_sequence(&mut project);
    let mut history = History::new(10);

    let before_track = project.clone();
    apply(
        &mut project,
        Command::timeline(
            main.clone(),
            TimelineEdit::AddTrack {
                id: String::new(),
                kind: TrackKind::Audio,
                name: "A2".into(),
            },
        ),
    )
    .unwrap();
    history.record(Scope::Sequence(main.clone()), before_track);

    let before_raster = project.clone();
    apply(
        &mut project,
        Command::timeline(
            portrait.clone(),
            TimelineEdit::SetSequenceRaster {
                width: 720,
                height: 1280,
            },
        ),
    )
    .unwrap();
    history.record(Scope::Sequence(portrait.clone()), before_raster);

    assert!(undo(&mut history, &mut project, &portrait));
    assert_eq!(
        (
            sequence(&project, &portrait).width,
            sequence(&project, &portrait).height
        ),
        (1080, 1920)
    );
    assert_eq!(sequence(&project, &main).tracks.len(), 2);

    assert!(undo(&mut history, &mut project, &main));
    assert_eq!(sequence(&project, &main).tracks.len(), 1);
    assert_eq!(sequence(&project, &portrait).width, 1080);
    assert!(!history.can_undo(&main));
}

#[test]
fn switching_sequences_is_not_recorded_as_an_edit() {
    let mut project = project();
    let portrait = add_portrait_sequence(&mut project);
    let switch = Command::Project(ProjectEdit::SwitchSequence {
        sequence_id: FIRST_SEQUENCE_ID.into(),
    });

    assert_eq!(switch.undo_scope(), None);
    apply(&mut project, switch).unwrap();
    assert_eq!(project.active_sequence_id, FIRST_SEQUENCE_ID);
    assert!(project.sequence(&portrait).is_some());
}
