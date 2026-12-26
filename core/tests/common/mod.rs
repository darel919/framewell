use framewell_core::edit::{Command, EditError, apply};
use framewell_core::model::{Clip, Media, MediaKind, Project, Sequence, Track, TrackKind, Us};
use std::collections::HashSet;

pub const ANY: &str = "*";
pub const SEQUENCE: &str = "sequence-main";

pub type Span = (&'static str, i64, i64, i64);

pub enum Expect {
    Tracks(Vec<(&'static str, Vec<Span>)>),
    Error(EditError),
}

pub struct Case {
    pub name: &'static str,
    pub project: Project,
    pub command: Command,
    pub expect: Expect,
}

pub fn case(name: &'static str, project: Project, command: Command, expect: Expect) -> Case {
    Case {
        name,
        project,
        command,
        expect,
    }
}

fn micros(ms: i64) -> Us {
    ms * 1_000
}

pub fn media(id: &str, kind: MediaKind) -> Media {
    Media {
        id: id.into(),
        kind,
        duration_us: micros(10_000),
        has_audio: true,
        ..Media::default()
    }
}

pub fn clip(id: &str, media_id: &str, start_ms: i64, duration_ms: i64, source_in_ms: i64) -> Clip {
    Clip {
        id: id.into(),
        media_id: Some(media_id.into()),
        start_us: micros(start_ms),
        duration_us: micros(duration_ms),
        source_in_us: micros(source_in_ms),
        ..Clip::default()
    }
}

pub fn linked(mut clip: Clip, link: &str) -> Clip {
    clip.link_id = Some(link.into());
    clip
}

pub fn track(id: &str, kind: TrackKind, clips: Vec<Clip>) -> Track {
    Track {
        id: id.into(),
        kind,
        clips,
        ..Track::default()
    }
}

pub fn locked(mut track: Track) -> Track {
    track.locked = true;
    track
}

pub fn project(tracks: Vec<Track>) -> Project {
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

fn layout(project: &Project, track_id: &str) -> Vec<(String, i64, i64, i64)> {
    let track = project.sequences[0]
        .tracks
        .iter()
        .find(|t| t.id == track_id)
        .unwrap_or_else(|| panic!("missing track {track_id}"));
    track
        .clips
        .iter()
        .map(|c| {
            (
                c.id.clone(),
                c.start_us / 1_000,
                c.duration_us / 1_000,
                c.source_in_us / 1_000,
            )
        })
        .collect()
}

fn assert_well_formed(project: &Project, name: &str) {
    let mut ids = HashSet::new();
    for track in &project.sequences[0].tracks {
        for pair in track.clips.windows(2) {
            assert!(
                pair[0].start_us <= pair[1].start_us,
                "{name}: clips out of order on {}",
                track.id
            );
            assert!(
                pair[0].end_us() <= pair[1].start_us,
                "{name}: overlap on {}",
                track.id
            );
        }
        for clip in &track.clips {
            assert!(clip.duration_us > 0, "{name}: empty clip {}", clip.id);
            assert!(
                ids.insert(clip.id.clone()),
                "{name}: duplicate clip id {}",
                clip.id
            );
        }
    }
}

pub fn run(case: Case) {
    let Case {
        name,
        mut project,
        command,
        expect,
    } = case;
    let before = project.clone();
    let result = apply(&mut project, command);
    match expect {
        Expect::Error(error) => {
            assert_eq!(result, Err(error), "{name}");
            assert_eq!(
                project, before,
                "{name}: a refused edit must leave the project unchanged"
            );
        }
        Expect::Tracks(tracks) => {
            assert_eq!(result, Ok(()), "{name}");
            assert_well_formed(&project, name);
            for (track_id, spans) in tracks {
                assert_spans(&project, track_id, &spans, name);
            }
        }
    }
}

fn assert_spans(project: &Project, track_id: &str, expected: &[Span], name: &str) {
    let actual = layout(project, track_id);
    assert_eq!(
        actual.len(),
        expected.len(),
        "{name}: clip count on {track_id}"
    );
    for ((id, start, duration, source_in), (want_id, want_start, want_duration, want_source)) in
        actual.iter().zip(expected)
    {
        assert!(
            *want_id == ANY || id.as_str() == *want_id,
            "{name}: clip id on {track_id} is {id}, want {want_id}"
        );
        assert_eq!(
            (start, duration, source_in),
            (want_start, want_duration, want_source),
            "{name}: timing of {id} on {track_id}"
        );
    }
}
