use framewell_core::edit::{
    ClipMove, Command, Edge, EditError, History, ProjectEdit, Scope, TimelineEdit, TrimMode, apply,
};
use framewell_core::model::{
    Bin, Clip, ClipKind, FIRST_SEQUENCE_ID, Keyframe, Marker, Media, MediaKind, Project, Sequence,
    Track, TrackKind,
};
use std::collections::BTreeMap;

fn video_media() -> Media {
    Media {
        id: "m1".into(),
        name: "clip.mp4".into(),
        kind: MediaKind::Video,
        duration_us: 10_000_000,
        ..Media::default()
    }
}

fn video_clip(id: &str, start_us: i64, duration_us: i64, source_in_us: i64) -> Clip {
    Clip {
        id: id.into(),
        kind: ClipKind::Media,
        media_id: Some("m1".into()),
        start_us,
        duration_us,
        source_in_us,
        ..Clip::default()
    }
}

fn project_with(clips: Vec<Clip>) -> Project {
    Project {
        sequences: vec![Sequence {
            id: FIRST_SEQUENCE_ID.into(),
            tracks: vec![Track {
                id: "v1".into(),
                kind: TrackKind::Video,
                clips,
                ..Track::default()
            }],
            ..Sequence::default()
        }],
        media: vec![video_media()],
        ..Project::default()
    }
}

fn two_clips() -> Project {
    project_with(vec![
        video_clip("a", 0, 1_000, 0),
        video_clip("b", 1_000, 1_000, 0),
    ])
}

fn keyframe(time_us: i64) -> Keyframe {
    Keyframe {
        time_us,
        ..Keyframe::default()
    }
}

#[test]
fn overlapping_clip_is_rejected_and_project_is_unchanged() {
    let mut project = two_clips();
    let before = project.clone();

    let overlapping = Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::AddClip {
            track_id: "v1".into(),
            clip: video_clip("c", 1_500, 1_000, 0),
        },
    );
    assert_eq!(
        apply(&mut project, overlapping),
        Err(EditError::Overlap {
            track_id: "v1".into(),
            clip_id: "c".into()
        })
    );
    assert_eq!(project, before);

    let touching = Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::AddClip {
            track_id: "v1".into(),
            clip: video_clip("c", 2_000, 500, 0),
        },
    );
    apply(&mut project, touching).unwrap();
    assert_eq!(project.sequences[0].tracks[0].clips.len(), 3);
}

#[test]
fn ripple_trim_end_pushes_later_clips() {
    let mut project = two_clips();
    let trim = Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::Trim {
            clip_id: "a".into(),
            edge: Edge::End,
            delta_us: 500,
            mode: TrimMode::Ripple,
        },
    );
    apply(&mut project, trim).unwrap();
    let clips = &project.sequences[0].tracks[0].clips;
    assert_eq!((clips[0].start_us, clips[0].duration_us), (0, 1_500));
    assert_eq!(clips[1].start_us, 1_500);

    let before = project.clone();
    let past_media = Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::Trim {
            clip_id: "a".into(),
            edge: Edge::End,
            delta_us: 10_000_000,
            mode: TrimMode::Ripple,
        },
    );
    assert_eq!(
        apply(&mut project, past_media),
        Err(EditError::SourceOutOfRange {
            clip_id: "a".into()
        })
    );
    assert_eq!(project, before);
}

#[test]
fn roll_moves_the_shared_boundary_and_keeps_neighbour_content_aligned() {
    let mut project = two_clips();
    let roll = Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::Trim {
            clip_id: "a".into(),
            edge: Edge::End,
            delta_us: 200,
            mode: TrimMode::Roll,
        },
    );
    apply(&mut project, roll).unwrap();
    let clips = &project.sequences[0].tracks[0].clips;
    assert_eq!(
        (
            clips[0].start_us,
            clips[0].duration_us,
            clips[0].source_in_us
        ),
        (0, 1_200, 0)
    );
    assert_eq!(
        (
            clips[1].start_us,
            clips[1].duration_us,
            clips[1].source_in_us
        ),
        (1_200, 800, 200)
    );

    let no_neighbour = Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::Trim {
            clip_id: "a".into(),
            edge: Edge::Start,
            delta_us: 100,
            mode: TrimMode::Roll,
        },
    );
    assert_eq!(
        apply(&mut project, no_neighbour),
        Err(EditError::Invalid(
            "roll needs an adjacent clip on that edge"
        ))
    );
}

#[test]
fn split_at_double_speed_maps_source_offsets() {
    let mut fast = video_clip("a", 0, 1_000, 0);
    fast.speed = 2.0;
    fast.fade_out_us = 300;
    fast.keyframes = BTreeMap::from([("opacity".to_owned(), vec![keyframe(100), keyframe(600)])]);
    let mut project = project_with(vec![fast]);

    let split = Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::Split {
            clip_id: "a".into(),
            at_us: 400,
        },
    );
    apply(&mut project, split).unwrap();

    let clips = &project.sequences[0].tracks[0].clips;
    let (left, right) = (&clips[0], &clips[1]);
    assert_eq!(
        (left.start_us, left.duration_us, left.source_in_us),
        (0, 400, 0)
    );
    assert_eq!(
        (right.start_us, right.duration_us, right.source_in_us),
        (400, 600, 800)
    );
    assert_eq!(right.source_in_us + right.duration_us * 2, 2_000);
    assert_eq!((left.fade_out_us, right.fade_out_us), (0, 300));
    assert_eq!(
        left.keyframes["opacity"]
            .iter()
            .map(|k| k.time_us)
            .collect::<Vec<_>>(),
        [100, 400]
    );
    assert_eq!(
        right.keyframes["opacity"]
            .iter()
            .map(|k| k.time_us)
            .collect::<Vec<_>>(),
        [0, 200]
    );

    let outside = Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::Split {
            clip_id: "a".into(),
            at_us: 1_000,
        },
    );
    assert_eq!(
        apply(&mut project, outside),
        Err(EditError::Invalid("split point must be inside the clip"))
    );
}

#[test]
fn history_keeps_only_the_newest_snapshots() {
    let mut project = project_with(Vec::new());
    let mut history = History::new(2);
    for n in 1..=3 {
        history.record(Scope::Sequence(FIRST_SEQUENCE_ID.into()), project.clone());
        let marker = Marker {
            id: format!("k{n}"),
            ..Marker::default()
        };
        apply(
            &mut project,
            Command::timeline(FIRST_SEQUENCE_ID, TimelineEdit::AddMarker { marker }),
        )
        .unwrap();
    }

    assert!(undo(&mut history, &mut project));
    assert!(undo(&mut history, &mut project));
    assert!(!undo(&mut history, &mut project));
    assert_eq!(project.sequences[0].markers.len(), 1);

    assert!(redo(&mut history, &mut project));
    assert_eq!(project.sequences[0].markers.len(), 2);
    history.record(Scope::Sequence(FIRST_SEQUENCE_ID.into()), project.clone());
    assert!(!redo(&mut history, &mut project));
}

#[test]
fn renaming_a_bin_keeps_its_media_assignment() {
    let bin = Bin {
        id: "b1".into(),
        name: "Old".into(),
        ..Bin::default()
    };
    let mut project = Project {
        bins: vec![bin.clone()],
        media: vec![Media {
            bin_id: Some("b1".into()),
            ..video_media()
        }],
        ..Project::default()
    };

    apply(
        &mut project,
        Command::Project(ProjectEdit::UpdateBin {
            bin: Bin {
                name: "New".into(),
                ..bin
            },
        }),
    )
    .unwrap();

    assert_eq!(project.bins[0].name, "New");
    assert_eq!(project.media[0].bin_id.as_deref(), Some("b1"));
}

#[test]
fn updating_an_unknown_bin_is_rejected() {
    let mut project = Project::default();
    let bin = Bin {
        id: "missing".into(),
        ..Bin::default()
    };

    assert_eq!(
        apply(
            &mut project,
            Command::Project(ProjectEdit::UpdateBin { bin })
        ),
        Err(EditError::NotFound {
            entity: "bin",
            id: "missing".into()
        })
    );
}

#[test]
fn moving_adjacent_clips_together_validates_only_the_final_layout() {
    let mut project = two_clips();
    let moves = ["a", "b"]
        .into_iter()
        .zip([500, 1_500])
        .map(|(id, start_us)| ClipMove {
            clip_id: id.into(),
            track_id: "v1".into(),
            start_us,
        })
        .collect();

    assert_eq!(
        apply(
            &mut project,
            Command::timeline(FIRST_SEQUENCE_ID, TimelineEdit::MoveClips { moves })
        ),
        Ok(())
    );
    let starts: Vec<i64> = project.sequences[0].tracks[0]
        .clips
        .iter()
        .map(|c| c.start_us)
        .collect();
    assert_eq!(starts, vec![500, 1_500]);
}

#[test]
fn splitting_linked_clips_keeps_each_side_linked_to_its_own_partner() {
    let mut project = project_with(vec![video_clip("v", 0, 4_000_000, 0)]);
    project.sequences[0].tracks[0].clips[0].link_id = Some("pair".into());
    let mut partner = video_clip("a", 0, 4_000_000, 0);
    partner.link_id = Some("pair".into());
    let mut second = project.sequences[0].tracks[0].clone();
    second.id = "other".into();
    second.clips = vec![partner];
    project.sequences[0].tracks.push(second);

    for clip_id in ["v", "a"] {
        apply(
            &mut project,
            Command::timeline(
                FIRST_SEQUENCE_ID,
                TimelineEdit::Split {
                    clip_id: clip_id.into(),
                    at_us: 1_000_000,
                },
            ),
        )
        .unwrap();
    }

    let links = |track: usize| -> Vec<Option<String>> {
        project.sequences[0].tracks[track]
            .clips
            .iter()
            .map(|c| c.link_id.clone())
            .collect()
    };
    assert_eq!(links(0), links(1));
    assert_ne!(links(0)[0], links(0)[1]);
}

#[test]
fn batch_is_all_or_nothing_when_one_clip_is_on_a_locked_track() {
    let mut project = project_with(vec![video_clip("v", 0, 4_000_000, 0)]);
    let mut locked = project.sequences[0].tracks[0].clone();
    locked.id = "locked".into();
    locked.locked = true;
    locked.clips = vec![video_clip("a", 0, 4_000_000, 0)];
    project.sequences[0].tracks.push(locked);
    let before = project.clone();

    let split = |clip_id: &str| TimelineEdit::Split {
        clip_id: clip_id.into(),
        at_us: 1_000_000,
    };
    let result = apply(
        &mut project,
        Command::timeline(
            FIRST_SEQUENCE_ID,
            TimelineEdit::Batch {
                commands: vec![split("v"), split("a")],
            },
        ),
    );

    assert!(result.is_err());
    assert_eq!(project, before);
}

#[test]
fn a_video_with_sound_can_place_its_audio_on_an_audio_track() {
    let mut project = project_with(vec![]);
    project.media[0].has_audio = true;
    let mut audio = project.sequences[0].tracks[0].clone();
    audio.id = "a1".into();
    audio.kind = TrackKind::Audio;
    project.sequences[0].tracks.push(audio);

    let placed = apply(
        &mut project,
        Command::timeline(
            FIRST_SEQUENCE_ID,
            TimelineEdit::AddClip {
                track_id: "a1".into(),
                clip: video_clip("sound", 0, 1_000_000, 0),
            },
        ),
    );

    assert!(placed.is_ok());
}

#[test]
fn slip_moves_the_source_by_the_clip_speed() {
    let mut clip = video_clip("a", 0, 1_000, 1_000);
    clip.speed = 2.0;
    let mut project = project_with(vec![clip]);

    let slip = Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::Slip {
            clip_id: "a".into(),
            delta_us: 500,
        },
    );
    apply(&mut project, slip).unwrap();

    assert_eq!(project.sequences[0].tracks[0].clips[0].source_in_us, 2_000);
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

fn redo(history: &mut History, project: &mut Project) -> bool {
    match history
        .prepare_redo(project, FIRST_SEQUENCE_ID)
        .expect("redo prepares")
    {
        Some(step) => {
            *project = history.commit(step);
            true
        }
        None => false,
    }
}
