mod common;

use common::{ANY, Case, Expect, case, clip, linked, locked, project, run, track};
use framewell_core::edit::{ClipPlacement, Command, EditError, TimelineEdit, apply};
use framewell_core::model::{Project, TrackKind};

fn standard() -> Project {
    project(vec![
        track(
            "v1",
            TrackKind::Video,
            vec![
                clip("a", "video", 0, 2000, 0),
                clip("b", "video", 2000, 2000, 2000),
            ],
        ),
        track("v2", TrackKind::Video, vec![clip("c", "video", 0, 4000, 0)]),
        track(
            "a1",
            TrackKind::Audio,
            vec![clip("w", "audio", 2000, 2000, 0)],
        ),
    ])
}

fn linked_pair() -> Project {
    project(vec![
        track(
            "v1",
            TrackKind::Video,
            vec![linked(clip("a", "video", 0, 4000, 0), "L")],
        ),
        track(
            "a1",
            TrackKind::Audio,
            vec![linked(clip("w", "audio", 0, 4000, 0), "L")],
        ),
    ])
}

fn placed(track_id: &str, clip_id: &str, media_id: &str, duration_ms: i64) -> ClipPlacement {
    ClipPlacement {
        track_id: track_id.into(),
        clip: clip(clip_id, media_id, 0, duration_ms, 0),
    }
}

fn insert(at_ms: i64, placements: Vec<ClipPlacement>) -> Command {
    Command::timeline(
        common::SEQUENCE,
        TimelineEdit::InsertClips {
            at_us: at_ms * 1_000,
            placements,
        },
    )
}

fn overwrite(at_ms: i64, placements: Vec<ClipPlacement>) -> Command {
    Command::timeline(
        common::SEQUENCE,
        TimelineEdit::OverwriteClips {
            at_us: at_ms * 1_000,
            placements,
        },
    )
}

fn insert_cases() -> Vec<Case> {
    vec![
        case(
            "append at the end of a track does not ripple",
            standard(),
            insert(4000, vec![placed("v1", "n", "video", 1000)]),
            Expect::Tracks(vec![
                (
                    "v1",
                    vec![
                        ("a", 0, 2000, 0),
                        ("b", 2000, 2000, 2000),
                        ("n", 4000, 1000, 0),
                    ],
                ),
                ("v2", vec![("c", 0, 4000, 0)]),
            ]),
        ),
        case(
            "insert at a clip boundary ripples the clips after it",
            standard(),
            insert(2000, vec![placed("v1", "n", "video", 1000)]),
            Expect::Tracks(vec![(
                "v1",
                vec![
                    ("a", 0, 2000, 0),
                    ("n", 2000, 1000, 0),
                    ("b", 3000, 2000, 2000),
                ],
            )]),
        ),
        case(
            "insert inside a clip splits it and ripples the right half",
            standard(),
            insert(1000, vec![placed("v1", "n", "video", 1000)]),
            Expect::Tracks(vec![(
                "v1",
                vec![
                    ("a", 0, 1000, 0),
                    ("n", 1000, 1000, 0),
                    (ANY, 2000, 1000, 1000),
                    ("b", 3000, 2000, 2000),
                ],
            )]),
        ),
        case(
            "insert into a locked target is refused",
            project(vec![locked(standard().sequences[0].tracks.remove(0))]),
            insert(1000, vec![placed("v1", "n", "video", 1000)]),
            Expect::Error(EditError::TrackLocked {
                track_id: "v1".into(),
            }),
        ),
        case(
            "untargeted tracks are not rippled",
            standard(),
            insert(1000, vec![placed("v2", "n", "video", 1000)]),
            Expect::Tracks(vec![
                ("v1", vec![("a", 0, 2000, 0), ("b", 2000, 2000, 2000)]),
                (
                    "v2",
                    vec![
                        ("c", 0, 1000, 0),
                        ("n", 1000, 1000, 0),
                        (ANY, 2000, 3000, 1000),
                    ],
                ),
            ]),
        ),
        case(
            "a locked track that is not targeted does not block the insert",
            {
                let mut tracks = standard().sequences.remove(0).tracks;
                tracks[0].locked = true;
                project(tracks)
            },
            insert(1000, vec![placed("v2", "n", "video", 1000)]),
            Expect::Tracks(vec![(
                "v2",
                vec![
                    ("c", 0, 1000, 0),
                    ("n", 1000, 1000, 0),
                    (ANY, 2000, 3000, 1000),
                ],
            )]),
        ),
        case(
            "a linked partner ripples with its clip",
            linked_pair(),
            insert(1000, vec![placed("v1", "n", "video", 1000)]),
            Expect::Tracks(vec![
                (
                    "v1",
                    vec![
                        ("a", 0, 1000, 0),
                        ("n", 1000, 1000, 0),
                        (ANY, 2000, 3000, 1000),
                    ],
                ),
                ("a1", vec![("w", 0, 1000, 0), (ANY, 2000, 3000, 1000)]),
            ]),
        ),
        case(
            "a linked partner on a locked track refuses the insert",
            {
                let mut tracks = linked_pair().sequences.remove(0).tracks;
                tracks[1].locked = true;
                project(tracks)
            },
            insert(1000, vec![placed("v1", "n", "video", 1000)]),
            Expect::Error(EditError::TrackLocked {
                track_id: "a1".into(),
            }),
        ),
        case(
            "a placed clip past the end of its media is refused",
            standard(),
            insert(1000, vec![placed("v1", "n", "video", 11_000)]),
            Expect::Error(EditError::SourceOutOfRange {
                clip_id: "n".into(),
            }),
        ),
        case(
            "placed clips must share one duration",
            standard(),
            insert(
                1000,
                vec![
                    placed("v1", "n", "video", 1000),
                    placed("a1", "m", "audio", 2000),
                ],
            ),
            Expect::Error(EditError::Invalid("placed clips must share one duration")),
        ),
        case(
            "one track takes only one placed clip",
            standard(),
            insert(
                1000,
                vec![
                    placed("v2", "n", "video", 1000),
                    placed("v2", "m", "video", 1000),
                ],
            ),
            Expect::Error(EditError::Invalid("each track takes one placed clip")),
        ),
        case(
            "an unknown target track is refused",
            standard(),
            insert(1000, vec![placed("missing", "n", "video", 1000)]),
            Expect::Error(EditError::NotFound {
                entity: "track",
                id: "missing".into(),
            }),
        ),
        case(
            "a negative edit point is refused",
            standard(),
            insert(-1, vec![placed("v1", "n", "video", 1000)]),
            Expect::Error(EditError::Invalid("edit point must not be negative")),
        ),
        case(
            "audio cannot be placed on a video track",
            standard(),
            insert(1000, vec![placed("v1", "n", "audio", 1000)]),
            Expect::Error(EditError::Invalid("audio media needs an audio track")),
        ),
    ]
}

fn overwrite_cases() -> Vec<Case> {
    vec![
        case(
            "overwrite on empty space adds the clip",
            standard(),
            overwrite(4000, vec![placed("v1", "n", "video", 1000)]),
            Expect::Tracks(vec![(
                "v1",
                vec![
                    ("a", 0, 2000, 0),
                    ("b", 2000, 2000, 2000),
                    ("n", 4000, 1000, 0),
                ],
            )]),
        ),
        case(
            "overwrite exactly over a clip replaces it",
            standard(),
            overwrite(2000, vec![placed("v1", "n", "video", 2000)]),
            Expect::Tracks(vec![("v1", vec![("a", 0, 2000, 0), ("n", 2000, 2000, 0)])]),
        ),
        case(
            "overwrite trims the clips on either side of its range",
            standard(),
            overwrite(1500, vec![placed("v1", "n", "video", 1000)]),
            Expect::Tracks(vec![(
                "v1",
                vec![
                    ("a", 0, 1500, 0),
                    ("n", 1500, 1000, 0),
                    (ANY, 2500, 1500, 2500),
                ],
            )]),
        ),
        case(
            "overwrite inside a clip keeps both sides",
            standard(),
            overwrite(1000, vec![placed("v1", "n", "video", 500)]),
            Expect::Tracks(vec![(
                "v1",
                vec![
                    ("a", 0, 1000, 0),
                    ("n", 1000, 500, 0),
                    (ANY, 1500, 500, 1500),
                    ("b", 2000, 2000, 2000),
                ],
            )]),
        ),
        case(
            "overwrite over several clips removes the covered ones",
            standard(),
            overwrite(1000, vec![placed("v1", "n", "video", 2000)]),
            Expect::Tracks(vec![(
                "v1",
                vec![
                    ("a", 0, 1000, 0),
                    ("n", 1000, 2000, 0),
                    (ANY, 3000, 1000, 3000),
                ],
            )]),
        ),
        case(
            "overwrite leaves other tracks alone",
            standard(),
            overwrite(1000, vec![placed("v2", "n", "video", 1000)]),
            Expect::Tracks(vec![
                ("v1", vec![("a", 0, 2000, 0), ("b", 2000, 2000, 2000)]),
                (
                    "v2",
                    vec![
                        ("c", 0, 1000, 0),
                        ("n", 1000, 1000, 0),
                        (ANY, 2000, 2000, 2000),
                    ],
                ),
            ]),
        ),
        case(
            "overwriting a linked clip cuts its partner over the same range",
            linked_pair(),
            overwrite(1000, vec![placed("v1", "n", "video", 1000)]),
            Expect::Tracks(vec![
                (
                    "v1",
                    vec![
                        ("a", 0, 1000, 0),
                        ("n", 1000, 1000, 0),
                        (ANY, 2000, 2000, 2000),
                    ],
                ),
                ("a1", vec![("w", 0, 1000, 0), (ANY, 2000, 2000, 2000)]),
            ]),
        ),
        case(
            "overwrite into a locked target is refused",
            project(vec![locked(standard().sequences[0].tracks.remove(0))]),
            overwrite(1000, vec![placed("v1", "n", "video", 1000)]),
            Expect::Error(EditError::TrackLocked {
                track_id: "v1".into(),
            }),
        ),
        case(
            "overwrite past the end of the media is refused",
            standard(),
            overwrite(1000, vec![placed("v1", "n", "video", 11_000)]),
            Expect::Error(EditError::SourceOutOfRange {
                clip_id: "n".into(),
            }),
        ),
    ]
}

#[test]
fn insert_clips_table() {
    insert_cases().into_iter().for_each(run);
}

#[test]
fn overwrite_clips_table() {
    overwrite_cases().into_iter().for_each(run);
}

#[test]
fn ripple_keeps_linked_halves_paired() {
    let mut project = linked_pair();
    apply(
        &mut project,
        insert(1000, vec![placed("v1", "n", "video", 1000)]),
    )
    .unwrap();

    let link_of = |track_id: &str| -> Vec<Option<String>> {
        project.sequences[0]
            .tracks
            .iter()
            .find(|t| t.id == track_id)
            .unwrap()
            .clips
            .iter()
            .map(|c| c.link_id.clone())
            .collect()
    };
    assert_eq!(link_of("v1")[2], link_of("a1")[1]);
    assert_eq!(link_of("v1")[2].as_deref(), Some("L@1000000"));
}

#[test]
fn source_edit_commands_decode_from_the_wire_format() {
    let insert_json = r#"{"scope":"timeline","sequenceId":"sequence-main","op":"insertClips","atUs":1000000,"placements":[{"trackId":"v1","clip":{"id":"n","mediaId":"video","durationUs":1000000}}]}"#;
    let slide_json = r#"{"scope":"timeline","sequenceId":"sequence-main","op":"slide","clipId":"b","deltaUs":500000}"#;
    let mut project = standard();

    apply(&mut project, serde_json::from_str(insert_json).unwrap()).unwrap();
    apply(&mut project, serde_json::from_str(slide_json).unwrap()).unwrap();

    let start_of_b = project.sequences[0].tracks[0]
        .clips
        .iter()
        .find(|c| c.id == "b")
        .map(|c| c.start_us);
    assert_eq!(start_of_b, Some(3_500_000));
}
