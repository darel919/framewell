mod common;

use common::{Case, Expect, case, clip, linked, locked, project, run, track};
use framewell_core::edit::{Command, EditError, TimelineEdit};
use framewell_core::model::{Project, TrackKind};

fn slide(clip_id: &str, delta_ms: i64) -> Command {
    Command::timeline(
        common::SEQUENCE,
        TimelineEdit::Slide {
            clip_id: clip_id.into(),
            delta_us: delta_ms * 1_000,
        },
    )
}

fn three_clips(speed: f32) -> Project {
    let mut next = clip("c", "video", 4000, 2000, 4000);
    next.speed = speed;
    project(vec![track(
        "v1",
        TrackKind::Video,
        vec![
            clip("a", "video", 0, 2000, 0),
            clip("b", "video", 2000, 2000, 2000),
            next,
        ],
    )])
}

fn pair() -> Project {
    project(vec![track(
        "v1",
        TrackKind::Video,
        vec![
            clip("a", "video", 0, 2000, 0),
            clip("b", "video", 2000, 2000, 2000),
        ],
    )])
}

fn gap() -> Project {
    project(vec![track(
        "v1",
        TrackKind::Video,
        vec![
            clip("a", "video", 0, 1000, 0),
            clip("b", "video", 3000, 1000, 0),
        ],
    )])
}

fn slide_cases() -> Vec<Case> {
    vec![
        case(
            "slide right trims the next clip and extends the previous one",
            three_clips(1.0),
            slide("b", 500),
            Expect::Tracks(vec![(
                "v1",
                vec![
                    ("a", 0, 2500, 0),
                    ("b", 2500, 2000, 2000),
                    ("c", 4500, 1500, 4500),
                ],
            )]),
        ),
        case(
            "slide left extends the next clip's head",
            three_clips(1.0),
            slide("b", -500),
            Expect::Tracks(vec![(
                "v1",
                vec![
                    ("a", 0, 1500, 0),
                    ("b", 1500, 2000, 2000),
                    ("c", 3500, 2500, 3500),
                ],
            )]),
        ),
        case(
            "slide needing source before the next clip's in point is refused",
            project(vec![track(
                "v1",
                TrackKind::Video,
                vec![
                    clip("a", "video", 0, 2000, 0),
                    clip("b", "video", 2000, 2000, 2000),
                    clip("c", "video", 4000, 2000, 0),
                ],
            )]),
            slide("b", -500),
            Expect::Error(EditError::InsufficientHandles {
                clip_id: "c".into(),
            }),
        ),
        case(
            "slide extending the previous clip past its media end is refused",
            project(vec![track(
                "v1",
                TrackKind::Video,
                vec![
                    clip("a", "video", 0, 1000, 8000),
                    clip("b", "video", 1000, 2000, 0),
                ],
            )]),
            slide("b", 1500),
            Expect::Error(EditError::InsufficientHandles {
                clip_id: "a".into(),
            }),
        ),
        case(
            "slide into empty space moves only the clip",
            gap(),
            slide("b", -1500),
            Expect::Tracks(vec![("v1", vec![("a", 0, 1000, 0), ("b", 1500, 1000, 0)])]),
        ),
        case(
            "slide into a clip that does not touch it is refused as an overlap",
            gap(),
            slide("b", -2500),
            Expect::Error(EditError::Overlap {
                track_id: "v1".into(),
                clip_id: "b".into(),
            }),
        ),
        case(
            "slide that would empty the previous clip is refused",
            pair(),
            slide("b", -2000),
            Expect::Error(EditError::Invalid("clip duration must be positive")),
        ),
        case(
            "slide that would empty the next clip is refused",
            project(vec![track(
                "v1",
                TrackKind::Video,
                vec![
                    clip("a", "video", 0, 2000, 0),
                    clip("b", "video", 2000, 2000, 2000),
                    clip("c", "video", 4000, 1000, 4000),
                ],
            )]),
            slide("b", 1500),
            Expect::Error(EditError::Invalid("clip duration must be positive")),
        ),
        case(
            "linked partner slides with its clip",
            project(vec![
                track(
                    "v1",
                    TrackKind::Video,
                    vec![
                        clip("a", "video", 0, 2000, 0),
                        linked(clip("b", "video", 2000, 2000, 2000), "L"),
                    ],
                ),
                track(
                    "a1",
                    TrackKind::Audio,
                    vec![
                        clip("w", "audio", 0, 2000, 0),
                        linked(clip("x", "audio", 2000, 2000, 2000), "L"),
                    ],
                ),
            ]),
            slide("b", 500),
            Expect::Tracks(vec![
                ("v1", vec![("a", 0, 2500, 0), ("b", 2500, 2000, 2000)]),
                ("a1", vec![("w", 0, 2500, 0), ("x", 2500, 2000, 2000)]),
            ]),
        ),
        case(
            "slide on a locked track is refused",
            project(vec![locked(three_clips(1.0).sequences[0].tracks.remove(0))]),
            slide("b", 500),
            Expect::Error(EditError::TrackLocked {
                track_id: "v1".into(),
            }),
        ),
        case(
            "the next clip's speed sets how much source moves",
            three_clips(2.0),
            slide("b", 500),
            Expect::Tracks(vec![(
                "v1",
                vec![
                    ("a", 0, 2500, 0),
                    ("b", 2500, 2000, 2000),
                    ("c", 4500, 1500, 5000),
                ],
            )]),
        ),
    ]
}

#[test]
fn slide_table() {
    slide_cases().into_iter().for_each(run);
}

#[test]
fn slide_and_roll_slice_keyed_neighbours_at_the_new_cut() {
    use framewell_core::edit::{Edge, TrimMode, apply};
    use framewell_core::model::{Easing, Keyframe};

    let mut project = three_clips(1.0);
    project.sequences[0].tracks[0].clips[2].speed_keys = vec![
        Keyframe {
            value: 2.0,
            out_easing: Easing::Hold,
            ..Keyframe::default()
        },
        Keyframe {
            time_us: 1_000_000,
            value: 0.5,
            ..Keyframe::default()
        },
    ];
    apply(&mut project, slide("b", 500)).expect("slide into keyed clip");
    let right = &project.sequences[0].tracks[0].clips[2];
    assert_eq!(right.source_in_us, 5_000_000);
    assert_eq!(right.speed_keys[1].time_us, 500_000);

    let roll = TimelineEdit::Trim {
        clip_id: "c".into(),
        edge: Edge::End,
        delta_us: -1_100_000,
        mode: TrimMode::Roll,
    };
    project.sequences[0].tracks[0]
        .clips
        .push(clip("d", "video", 6000, 1000, 2000));
    apply(&mut project, Command::timeline(common::SEQUENCE, roll)).expect("roll back");
    let left = &project.sequences[0].tracks[0].clips[2];
    assert_eq!(left.speed_keys[1].time_us, 400_000);
    assert_eq!(left.speed_keys[1].value, 2.0);
}
