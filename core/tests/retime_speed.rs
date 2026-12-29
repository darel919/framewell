use framewell_core::edit::{Command, EditError, TimelineEdit, apply};
use framewell_core::model::{
    Clip, ClipKind, FIRST_SEQUENCE_ID, Media, MediaKind, Project, Rate, Sequence, Track, TrackKind,
};

const SOURCE_US: i64 = 2_000_000;
const NTSC_VIDEO: (u32, u32) = (30_000, 1_001);

fn project(fps: (u32, u32)) -> Project {
    Project {
        sequences: vec![Sequence {
            id: FIRST_SEQUENCE_ID.into(),
            fps_num: fps.0,
            fps_den: fps.1,
            tracks: vec![Track {
                id: "v1".into(),
                kind: TrackKind::Video,
                clips: vec![Clip {
                    id: "c1".into(),
                    kind: ClipKind::Media,
                    media_id: Some("m1".into()),
                    duration_us: SOURCE_US,
                    ..Clip::default()
                }],
                ..Track::default()
            }],
            ..Sequence::default()
        }],
        media: vec![Media {
            id: "m1".into(),
            kind: MediaKind::Video,
            duration_us: 60_000_000,
            ..Media::default()
        }],
        ..Project::default()
    }
}

fn set_speed(speed: f32) -> Command {
    Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::SetSpeed {
            clip_id: "c1".into(),
            speed,
        },
    )
}

fn clip(project: &Project) -> &Clip {
    &project.sequences[0].tracks[0].clips[0]
}

#[test]
fn speed_changes_map_source_span_to_output_within_one_frame() {
    for fps in [(24, 1), NTSC_VIDEO] {
        let frame_us = Rate::new(fps.0, fps.1).expect("positive rate").time_of(1) as f64;
        let mut project = project(fps);
        for speed in [2.5_f32, 0.4, 1.0, 3.7, 0.25] {
            apply(&mut project, set_speed(speed)).expect("speed in range");
            let expected = SOURCE_US as f64 / f64::from(speed);
            let actual = clip(&project).duration_us as f64;
            assert!(
                (actual - expected).abs() <= frame_us,
                "speed {speed} at {fps:?}: output {actual} us, expected {expected} us"
            );
        }
    }
}

#[test]
fn speed_outside_the_supported_range_is_rejected_without_touching_the_clip() {
    let mut project = project((24, 1));
    let error = apply(&mut project, set_speed(11.0)).expect_err("speed above the maximum");
    assert!(matches!(error, EditError::Invalid(_)));
    assert_eq!(clip(&project).duration_us, SOURCE_US);
    assert_eq!(clip(&project).speed, 1.0);
}
