use framewell_core::edit::{
    Command, Edge, EditError, History, Scope, TimelineEdit, TrimMode, apply,
};
use framewell_core::model::{
    Clip, FIRST_SEQUENCE_ID, Media, MediaKind, Project, Sequence, Track, TrackKind,
};

type Span = (&'static str, i64, i64, i64);

enum Expect {
    Spans(Vec<Span>),
    Error(EditError),
}

struct Case {
    name: &'static str,
    project: Project,
    command: Command,
    expect: Expect,
}

fn clip(id: &str, start_ms: i64, duration_ms: i64, source_in_ms: i64, speed: f32) -> Clip {
    Clip {
        id: id.into(),
        media_id: Some("video".into()),
        start_us: start_ms * 1_000,
        duration_us: duration_ms * 1_000,
        source_in_us: source_in_ms * 1_000,
        speed,
        ..Clip::default()
    }
}

fn project(track: Track) -> Project {
    Project {
        media: vec![Media {
            id: "video".into(),
            kind: MediaKind::Video,
            duration_us: 10_000_000,
            ..Media::default()
        }],
        sequences: vec![Sequence {
            id: FIRST_SEQUENCE_ID.into(),
            tracks: vec![track],
            ..Sequence::default()
        }],
        ..Project::default()
    }
}

fn video_track(first_speed: f32, locked: bool) -> Track {
    Track {
        id: "v1".into(),
        kind: TrackKind::Video,
        locked,
        clips: vec![
            clip("a", 0, 2000, 0, first_speed),
            clip("b", 2000, 2000, 0, 1.0),
        ],
        ..Track::default()
    }
}

fn trim(clip_id: &str, edge: Edge, delta_ms: i64, mode: TrimMode) -> Command {
    Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::Trim {
            clip_id: clip_id.into(),
            edge,
            delta_us: delta_ms * 1_000,
            mode,
        },
    )
}

fn slip(clip_id: &str, delta_ms: i64) -> Command {
    Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::Slip {
            clip_id: clip_id.into(),
            delta_us: delta_ms * 1_000,
        },
    )
}

fn ripple_cases() -> Vec<Case> {
    vec![
        Case {
            name: "ripple end trim lengthens a clip and pushes the next clip right",
            project: project(video_track(1.0, false)),
            command: trim("a", Edge::End, 500, TrimMode::Ripple),
            expect: Expect::Spans(vec![("a", 0, 2500, 0), ("b", 2500, 2000, 0)]),
        },
        Case {
            name: "ripple end trim shortens a clip and pulls the next clip left",
            project: project(video_track(1.0, false)),
            command: trim("a", Edge::End, -500, TrimMode::Ripple),
            expect: Expect::Spans(vec![("a", 0, 1500, 0), ("b", 1500, 2000, 0)]),
        },
        Case {
            name: "ripple start trim keeps the clip start and pulls the next clip left",
            project: project(video_track(1.0, false)),
            command: trim("a", Edge::Start, 500, TrimMode::Ripple),
            expect: Expect::Spans(vec![("a", 0, 1500, 500), ("b", 1500, 2000, 0)]),
        },
        Case {
            name: "ripple past the end of the media is refused",
            project: project(video_track(1.0, false)),
            command: trim("a", Edge::End, 9000, TrimMode::Ripple),
            expect: Expect::Error(EditError::SourceOutOfRange {
                clip_id: "a".into(),
            }),
        },
    ]
}

fn roll_cases() -> Vec<Case> {
    vec![
        Case {
            name: "roll end moves the shared boundary and the neighbour's source with it",
            project: project(video_track(1.0, false)),
            command: trim("a", Edge::End, 200, TrimMode::Roll),
            expect: Expect::Spans(vec![("a", 0, 2200, 0), ("b", 2200, 1800, 200)]),
        },
        Case {
            name: "roll start moves the same boundary from the right clip",
            project: project(video_track(1.0, false)),
            command: trim("b", Edge::Start, 300, TrimMode::Roll),
            expect: Expect::Spans(vec![("a", 0, 2300, 0), ("b", 2300, 1700, 300)]),
        },
        Case {
            name: "roll on an edge with no adjacent clip is refused",
            project: project(video_track(1.0, false)),
            command: trim("a", Edge::Start, 100, TrimMode::Roll),
            expect: Expect::Error(EditError::Invalid(
                "roll needs an adjacent clip on that edge",
            )),
        },
        Case {
            name: "roll on a locked track is refused",
            project: project(video_track(1.0, true)),
            command: trim("a", Edge::End, 200, TrimMode::Roll),
            expect: Expect::Error(EditError::TrackLocked {
                track_id: "v1".into(),
            }),
        },
    ]
}

fn slip_cases() -> Vec<Case> {
    vec![
        Case {
            name: "slip moves the source window and keeps the timeline placement",
            project: project(video_track(1.0, false)),
            command: slip("a", 500),
            expect: Expect::Spans(vec![("a", 0, 2000, 500), ("b", 2000, 2000, 0)]),
        },
        Case {
            name: "slip scales the source offset by the clip speed",
            project: project(video_track(2.0, false)),
            command: slip("a", 500),
            expect: Expect::Spans(vec![("a", 0, 2000, 1000), ("b", 2000, 2000, 0)]),
        },
        Case {
            name: "slip past the end of the media is refused",
            project: project(video_track(1.0, false)),
            command: slip("a", 9000),
            expect: Expect::Error(EditError::SourceOutOfRange {
                clip_id: "a".into(),
            }),
        },
    ]
}

fn cases() -> Vec<Case> {
    ripple_cases()
        .into_iter()
        .chain(roll_cases())
        .chain(slip_cases())
        .collect()
}

fn layout(project: &Project) -> Vec<(String, i64, i64, i64)> {
    project.sequences[0].tracks[0]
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

fn owned(spans: &[Span]) -> Vec<(String, i64, i64, i64)> {
    spans
        .iter()
        .map(|(id, start, duration, source_in)| ((*id).to_owned(), *start, *duration, *source_in))
        .collect()
}

#[test]
fn ripple_roll_and_slip_table() {
    for Case {
        name,
        mut project,
        command,
        expect,
    } in cases()
    {
        let before = project.clone();
        let result = apply(&mut project, command);
        match expect {
            Expect::Spans(spans) => {
                assert_eq!(result, Ok(()), "{name}");
                assert_eq!(layout(&project), owned(&spans), "{name}");
            }
            Expect::Error(error) => {
                assert_eq!(result, Err(error), "{name}");
                assert_eq!(
                    project, before,
                    "{name}: a refused edit changed the project"
                );
            }
        }
    }
}

#[test]
fn every_accepted_ripple_roll_and_slip_undoes_to_the_exact_prior_project() {
    for Case {
        name,
        project,
        command,
        expect,
    } in cases()
    {
        if matches!(expect, Expect::Spans(_)) {
            undoes_exactly(name, project, command);
        }
    }
}

fn undoes_exactly(name: &str, mut project: Project, command: Command) {
    let before = project.clone();
    let mut history = History::new(4);
    history.record(Scope::Sequence(FIRST_SEQUENCE_ID.into()), project.clone());
    apply(&mut project, command).unwrap_or_else(|error| panic!("{name}: {error:?}"));
    let step = history
        .prepare_undo(&project, FIRST_SEQUENCE_ID)
        .expect("undo prepares")
        .unwrap_or_else(|| panic!("{name}: nothing to undo"));
    let restored = history.commit(step);
    assert_eq!(
        without_revisions(restored),
        without_revisions(before),
        "{name}: undo is not exact"
    );
}

fn without_revisions(mut project: Project) -> Project {
    for sequence in &mut project.sequences {
        sequence.revision = 0;
    }
    project
}
