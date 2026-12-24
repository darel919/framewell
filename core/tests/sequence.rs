use framewell_core::edit::{Command, apply};
use framewell_core::model::{Clip, ClipKind, Media, Project, Track, TrackKind};

fn project() -> Project {
    Project {
        media: vec![Media {
            id: "m1".into(),
            duration_us: 1_000,
            ..Media::default()
        }],
        tracks: vec![Track {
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
        }],
        ..Project::default()
    }
}

#[test]
fn sequences_keep_their_own_format_and_clips() {
    let mut project = project();
    let original = project.sequence_id.clone();
    let portrait = Command::AddSequence {
        name: "Portrait".into(),
        fps_num: 25,
        fps_den: 1,
        width: 1080,
        height: 1920,
    };
    apply(&mut project, portrait).unwrap();
    assert_eq!((project.width, project.height), (1080, 1920));
    assert!(project.tracks.iter().all(|t| t.clips.is_empty()));

    let remove_media = Command::RemoveMedia {
        media_id: "m1".into(),
    };
    assert!(apply(&mut project, remove_media).is_err());

    let back = Command::SwitchSequence {
        sequence_id: original,
    };
    apply(&mut project, back).unwrap();
    assert_eq!((project.width, project.height), (1920, 1080));
    assert_eq!(project.tracks[0].clips[0].id, "c1");
    assert_eq!(project.sequences[0].name, "Portrait");
}

#[test]
fn the_last_sequence_cannot_be_removed() {
    let mut project = project();
    let remove = Command::RemoveSequence {
        sequence_id: project.sequence_id.clone(),
    };
    assert!(apply(&mut project, remove).is_err());
}
