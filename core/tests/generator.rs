use framewell_core::edit::{Command, Edge, EditError, TimelineEdit, TrimMode, apply};
use framewell_core::model::{
    Clip, ClipKind, FIRST_SEQUENCE_ID, Generator, GeneratorPattern, Keyframe, Media, MediaKind,
    Project, Sequence, Track, TrackKind,
};
use serde_json::json;
use std::collections::BTreeMap;

fn project(track_kind: TrackKind) -> Project {
    Project {
        sequences: vec![Sequence {
            id: FIRST_SEQUENCE_ID.into(),
            tracks: vec![Track {
                id: "t1".into(),
                kind: track_kind,
                ..Track::default()
            }],
            ..Sequence::default()
        }],
        media: vec![Media {
            id: "m1".into(),
            kind: MediaKind::Video,
            duration_us: 10_000_000,
            ..Media::default()
        }],
        ..Project::default()
    }
}

fn generator_clip(id: &str) -> Clip {
    Clip {
        id: id.into(),
        kind: ClipKind::Generator,
        duration_us: 5_000_000,
        generator: Some(Generator::default()),
        ..Clip::default()
    }
}

fn add(project: &mut Project, clip: Clip) -> Result<(), EditError> {
    apply(
        project,
        Command::timeline(
            FIRST_SEQUENCE_ID,
            TimelineEdit::AddClip {
                track_id: "t1".into(),
                clip,
            },
        ),
    )
}

fn key(time_us: i64) -> Keyframe {
    Keyframe {
        time_us,
        ..Keyframe::default()
    }
}

#[test]
fn generator_clips_use_the_wire_names_the_app_reads_and_legacy_clips_still_load() {
    let clip = Clip {
        generator: Some(Generator {
            pattern: GeneratorPattern::Solid,
            color_argb: 0xFF00_FF00,
            ..Generator::default()
        }),
        ..generator_clip("g1")
    };

    let wire = serde_json::to_value(&clip).unwrap();
    assert_eq!(wire["kind"], "generator");
    assert_eq!(
        wire["generator"],
        json!({ "pattern": "solid", "colorArgb": 0xFF00_FF00_u32 })
    );
    assert_eq!(serde_json::from_value::<Clip>(wire).unwrap(), clip);

    let legacy: Clip =
        serde_json::from_str(r#"{"id":"c1","kind":"media","mediaId":"m1","durationUs":1000}"#)
            .unwrap();
    assert_eq!(legacy.generator, None);
}

#[test]
fn generator_rules_reject_wrong_track_missing_generator_and_media_references() {
    let mut audio = project(TrackKind::Audio);
    assert_eq!(
        add(&mut audio, generator_clip("g1")),
        Err(EditError::Invalid("generator clips need a video track"))
    );

    let mut video = project(TrackKind::Video);
    let missing = Clip {
        generator: None,
        ..generator_clip("g2")
    };
    assert_eq!(
        add(&mut video, missing),
        Err(EditError::Invalid("generator clips need a generator"))
    );
    let referencing = Clip {
        media_id: Some("m1".into()),
        ..generator_clip("g3")
    };
    assert_eq!(
        add(&mut video, referencing),
        Err(EditError::Invalid("only media clips reference media"))
    );
    let media_with_generator = Clip {
        kind: ClipKind::Media,
        media_id: Some("m1".into()),
        ..generator_clip("g4")
    };
    assert_eq!(
        add(&mut video, media_with_generator),
        Err(EditError::Invalid("only generator clips carry a generator"))
    );
    assert!(video.sequences[0].tracks[0].clips.is_empty());

    add(&mut video, generator_clip("g5")).unwrap();
    assert_eq!(video.sequences[0].tracks[0].clips.len(), 1);
}

#[test]
fn generator_clips_duplicate_as_new_clips_with_the_same_pattern() {
    let mut video = project(TrackKind::Video);
    let grey_ramp = Generator {
        pattern: GeneratorPattern::GrayRamp,
        color_argb: 0,
        ..Generator::default()
    };
    add(
        &mut video,
        Clip {
            generator: Some(grey_ramp),
            ..generator_clip("g1")
        },
    )
    .unwrap();

    let copy = Clip {
        id: String::new(),
        start_us: 5_000_000,
        ..video.sequences[0].tracks[0].clips[0].clone()
    };
    add(&mut video, copy).unwrap();

    let clips = &video.sequences[0].tracks[0].clips;
    assert_eq!(clips.len(), 2);
    assert_ne!(clips[0].id, clips[1].id);
    assert!(clips.iter().all(|c| c.generator == Some(grey_ramp)));
}

#[test]
fn generator_clips_trim_and_split_keeping_pattern_and_splitting_keyframes() {
    let mut video = project(TrackKind::Video);
    let pluge = Generator {
        pattern: GeneratorPattern::Pluge,
        color_argb: 0,
        ..Generator::default()
    };
    let keyed = Clip {
        generator: Some(pluge),
        keyframes: BTreeMap::from([("x".to_owned(), vec![key(0), key(4_000_000)])]),
        ..generator_clip("g1")
    };
    add(&mut video, keyed).unwrap();

    apply(
        &mut video,
        Command::timeline(
            FIRST_SEQUENCE_ID,
            TimelineEdit::Trim {
                clip_id: "g1".into(),
                edge: Edge::End,
                delta_us: -1_000_000,
                mode: TrimMode::Normal,
            },
        ),
    )
    .unwrap();
    apply(
        &mut video,
        Command::timeline(
            FIRST_SEQUENCE_ID,
            TimelineEdit::Split {
                clip_id: "g1".into(),
                at_us: 2_000_000,
            },
        ),
    )
    .unwrap();

    let clips = &video.sequences[0].tracks[0].clips;
    assert_eq!(clips.len(), 2);
    assert_eq!(clips[1].start_us, 2_000_000);
    for clip in clips {
        assert_eq!(clip.kind, ClipKind::Generator);
        assert_eq!(clip.generator, Some(pluge));
        assert_eq!(clip.duration_us, 2_000_000);
        let times: Vec<i64> = clip.keyframes["x"].iter().map(|k| k.time_us).collect();
        assert_eq!(times, vec![0, 2_000_000]);
    }
}
