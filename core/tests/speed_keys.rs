use framewell_core::edit::{Command, EditError, TimelineEdit, apply};
use framewell_core::model::{
    Clip, ClipKind, EasePreset, FIRST_SEQUENCE_ID, Keyframe, Media, MediaKind, Project, Rate,
    Sequence, Track, TrackKind,
};
use framewell_core::reference::timeline::source::source_time;
use framewell_core::render::keyframe_value;
use framewell_core::retime::speed_curve;

const SOURCE_US: i64 = 2_000_000;

fn frame_us() -> i64 {
    Rate::new(30, 1).expect("positive rate").time_of(1)
}

fn project() -> Project {
    Project {
        sequences: vec![Sequence {
            id: FIRST_SEQUENCE_ID.into(),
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

fn set_key(project: &mut Project, timeline_us: i64, speed: f32) -> Result<(), EditError> {
    apply(
        project,
        Command::timeline(
            FIRST_SEQUENCE_ID,
            TimelineEdit::SetSpeedKey {
                clip_id: "c1".into(),
                timeline_us,
                speed,
                preset: EasePreset::EaseInOut,
            },
        ),
    )
}

fn ramped() -> Project {
    let mut project = project();
    set_key(&mut project, 0, 1.0).expect("key at the start");
    set_key(&mut project, SOURCE_US, 0.5).expect("key at the end");
    project
}

fn clip(project: &Project) -> &Clip {
    &project.sequences[0].tracks[0].clips[0]
}

fn reference_source_us(keys: &[Keyframe], timeline_us: i64) -> f64 {
    const STEP_US: i64 = 5_000;
    let mut total = 0.0;
    let mut start = 0;
    while start < timeline_us {
        let end = (start + STEP_US).min(timeline_us);
        let left = f64::from(keyframe_value(keys, start, 1.0));
        let right = f64::from(keyframe_value(keys, end, 1.0));
        total += 0.5 * (left + right) * (end - start) as f64;
        start = end;
    }
    total
}

#[test]
fn ramp_duration_and_sampled_source_times_follow_the_integral() {
    let project = ramped();
    let clip = clip(&project);
    assert!(
        clip.duration_us > SOURCE_US,
        "a slowing ramp lengthens the clip"
    );
    let whole = speed_curve(clip).source_at(clip.duration_us);
    assert!((whole - SOURCE_US).abs() <= frame_us());
    for step in 0..=10_i64 {
        let timeline_us = clip.duration_us * step / 10;
        let expected = reference_source_us(&clip.speed_keys, timeline_us);
        let actual = (source_time(clip, timeline_us) - clip.source_in_us) as f64;
        assert!(
            (actual - expected).abs() <= frame_us() as f64,
            "sample {step}: {actual} us, expected {expected} us"
        );
    }
}

#[test]
fn split_inside_a_ramp_carries_the_keys_and_the_source_position() {
    let mut project = ramped();
    let whole = clip(&project).clone();
    let at_us = whole.duration_us / 2;
    apply(
        &mut project,
        Command::timeline(
            FIRST_SEQUENCE_ID,
            TimelineEdit::Split {
                clip_id: "c1".into(),
                at_us,
            },
        ),
    )
    .expect("split inside the ramp");
    let clips = &project.sequences[0].tracks[0].clips;
    let (left, right) = (&clips[0], &clips[1]);
    assert_eq!(left.duration_us + right.duration_us, whole.duration_us);
    assert_eq!(
        right.source_in_us,
        whole.source_in_us + speed_curve(&whole).source_at(at_us)
    );
    assert_eq!(left.speed_keys.last().map(|key| key.time_us), Some(at_us));
    assert_eq!(right.speed_keys.first().map(|key| key.time_us), Some(0));
    let rejoined = speed_curve(left).source_at(left.duration_us)
        + speed_curve(right).source_at(right.duration_us);
    assert!((rejoined - SOURCE_US).abs() <= frame_us());
}

#[test]
fn speed_key_past_the_clip_end_is_rejected_and_the_project_is_unchanged() {
    let mut project = project();
    let before = project.clone();
    let error = set_key(&mut project, SOURCE_US + 1, 0.5).expect_err("playhead past the clip");
    assert_eq!(
        error,
        EditError::Invalid("the playhead must be inside the clip")
    );
    assert_eq!(project, before);
}

#[test]
fn full_length_speedup_keeps_keys_reachable_and_can_be_cleared() {
    let mut project = project();
    project.media[0].duration_us = 10_000_000;
    project.sequences[0].tracks[0].clips[0].duration_us = 10_000_000;
    set_key(&mut project, 9_000_000, 3.0).expect("3x on full media");
    let fast = clip(&project);
    assert_eq!(fast.duration_us, 3_333_333);
    assert!(fast.speed_keys[0].time_us <= fast.duration_us);
    set_key(&mut project, 0, 4.0).expect("shorten the ramp again");
    let ramp = clip(&project);
    assert_eq!(ramp.speed_keys.len(), 2);
    assert_eq!(ramp.speed_keys[1].time_us, ramp.duration_us);
    let span = speed_curve(ramp).source_at(ramp.duration_us);
    assert!((9_999_990..=10_000_000).contains(&span));
    let clear = serde_json::from_value(serde_json::json!({
        "scope": "timeline", "sequenceId": FIRST_SEQUENCE_ID,
        "op": "clearSpeedKeys", "clipId": "c1"
    }))
    .expect("clear command");
    apply(&mut project, clear).expect("clear without a playhead");
    assert!(clip(&project).speed_keys.is_empty());
    assert_eq!(clip(&project).duration_us, span);
}
