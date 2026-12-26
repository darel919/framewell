use framewell_core::edit::{ClipMove, Command, Edge, TimelineEdit, TrimMode, apply};
use framewell_core::model::{
    Clip, Marker, Media, MediaKind, Project, Sequence, Track, TrackKind, validate,
};

const MS: i64 = 1_000;
const SEQUENCE: &str = "sequence-main";

fn project(tracks: Vec<Track>) -> Project {
    Project {
        media: vec![
            media("video", MediaKind::Video),
            media("audio", MediaKind::Audio),
        ],
        sequences: vec![Sequence {
            id: SEQUENCE.into(),
            tracks,
            ..Sequence::default()
        }],
        ..Project::default()
    }
}

fn media(id: &str, kind: MediaKind) -> Media {
    Media {
        id: id.into(),
        kind,
        duration_us: 10_000 * MS,
        has_audio: true,
        ..Media::default()
    }
}

fn track(id: &str, kind: TrackKind, clips: Vec<Clip>) -> Track {
    Track {
        id: id.into(),
        kind,
        clips,
        ..Track::default()
    }
}

fn clip(id: &str, media_id: &str, start_ms: i64, duration_ms: i64, source_in_ms: i64) -> Clip {
    Clip {
        id: id.into(),
        media_id: Some(media_id.into()),
        start_us: start_ms * MS,
        duration_us: duration_ms * MS,
        source_in_us: source_in_ms * MS,
        ..Clip::default()
    }
}

fn project_with_offline_video() -> Project {
    let mut project = project(vec![
        track(
            "v1",
            TrackKind::Video,
            vec![
                clip("a", "video", 0, 2000, 0),
                clip("b", "video", 2000, 2000, 2000),
            ],
        ),
        track("a1", TrackKind::Audio, vec![clip("w", "audio", 0, 4000, 0)]),
    ]);
    for media in &mut project.media {
        media.offline = media.id == "video";
    }
    project
}

fn marker(id: &str, at_ms: i64, name: &str) -> Marker {
    Marker {
        id: id.into(),
        time_us: at_ms * MS,
        name: name.into(),
        color_argb: 0xFFFF_0000,
    }
}

fn edits() -> Vec<TimelineEdit> {
    vec![
        TimelineEdit::Trim {
            clip_id: "b".into(),
            edge: Edge::End,
            delta_us: -500 * MS,
            mode: TrimMode::Normal,
        },
        TimelineEdit::Slip {
            clip_id: "a".into(),
            delta_us: 100 * MS,
        },
        TimelineEdit::MoveClip {
            clip_id: "b".into(),
            track_id: "v1".into(),
            start_us: 2500 * MS,
        },
        TimelineEdit::AddMarker {
            marker: marker("m1", 1000, "cue"),
        },
        TimelineEdit::Trim {
            clip_id: "b".into(),
            edge: Edge::Start,
            delta_us: 100 * MS,
            mode: TrimMode::Normal,
        },
        TimelineEdit::MoveClips {
            moves: vec![ClipMove {
                clip_id: "a".into(),
                track_id: "v1".into(),
                start_us: 100 * MS,
            }],
        },
        TimelineEdit::SetSpeed {
            clip_id: "a".into(),
            speed: 2.0,
        },
        TimelineEdit::AddMarker {
            marker: marker("m2", 3000, "outro"),
        },
        TimelineEdit::UpdateMarker {
            marker: marker("m1", 1000, "cue 2"),
        },
        TimelineEdit::Slip {
            clip_id: "b".into(),
            delta_us: -50 * MS,
        },
    ]
}

fn find_clip<'a>(project: &'a Project, track_id: &str, clip_id: &str) -> &'a Clip {
    project.sequences[0]
        .tracks
        .iter()
        .find(|track| track.id == track_id)
        .and_then(|track| track.clips.iter().find(|clip| clip.id == clip_id))
        .unwrap_or_else(|| panic!("missing clip {clip_id} on {track_id}"))
}

#[test]
fn timeline_edits_continue_while_a_source_is_offline() {
    let mut project = project_with_offline_video();
    for (index, timeline_edit) in edits().into_iter().enumerate() {
        let command = Command::timeline(SEQUENCE, timeline_edit);
        assert_eq!(
            apply(&mut project, command),
            Ok(()),
            "edit {index} while offline"
        );
    }

    assert_eq!(validate(&project), Ok(()));
    let video_ids: Vec<&str> = project.sequences[0].tracks[0]
        .clips
        .iter()
        .map(|clip| clip.id.as_str())
        .collect();
    assert_eq!(video_ids, ["a", "b"]);
    assert_eq!(find_clip(&project, "a1", "w").duration_us, 4000 * MS);

    let b = find_clip(&project, "v1", "b");
    assert_eq!(
        (b.start_us, b.duration_us, b.source_in_us),
        (2600 * MS, 1400 * MS, 2050 * MS)
    );
    let markers: Vec<&str> = project.sequences[0]
        .markers
        .iter()
        .map(|marker| marker.name.as_str())
        .collect();
    assert_eq!(markers, ["cue 2", "outro"]);
}
