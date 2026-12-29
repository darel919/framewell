use framewell_core::audio_tools::call;
use framewell_core::audio_tools::cut_plan::{CutFollower, CutTarget, plan_silence_cuts};
use framewell_core::audio_tools::envelope::Envelope;
use framewell_core::audio_tools::range::TimeRange;
use framewell_core::audio_tools::silence::{SilenceSettings, detect_silences};
use framewell_core::audio_tools::sync_by_sound::{SyncRefusal, SyncResult, estimate_sync};
use framewell_core::model::{Clip, Marker};
use serde_json::{Value, json};

const HOP_US: i64 = 20_000;
const FRAMES: usize = 1_000;
const DURATION_US: i64 = 20_000_000;
const MAX_LAG_US: i64 = 10_000_000;
const DELAY_FRAMES: usize = 125;
const SOUND: f32 = 0.5;

fn noise(seed: u64, frames: usize) -> Vec<f32> {
    let mut state = seed;
    (0..frames)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 40) as f32 / (1_u64 << 24) as f32
        })
        .collect()
}

fn envelope(values: Vec<f32>) -> Envelope {
    Envelope {
        start_us: 0,
        duration_us: DURATION_US,
        hop_us: HOP_US,
        values,
    }
}

fn range(start_us: i64, end_us: i64) -> TimeRange {
    TimeRange { start_us, end_us }
}

fn clip(id: &str, start_us: i64, duration_us: i64) -> Clip {
    Clip {
        id: id.to_owned(),
        start_us,
        duration_us,
        ..Clip::default()
    }
}

fn target(clip: Clip) -> CutTarget {
    CutTarget {
        clip,
        track_locked: false,
    }
}

fn plan(
    targets: &[CutTarget],
    ranges: &[TimeRange],
    followers: &[CutFollower],
    markers: &[Marker],
) -> Value {
    serde_json::to_value(plan_silence_cuts(targets, ranges, followers, markers))
        .expect("plan serializes")
}

#[test]
fn recovers_known_offset_of_the_same_sound_on_another_clip() {
    let sound = noise(7, FRAMES);
    let fresh = noise(99, FRAMES);
    let delayed: Vec<f32> = (0..FRAMES)
        .map(|index| {
            if index < DELAY_FRAMES {
                fresh[index]
            } else {
                sound[index - DELAY_FRAMES]
            }
        })
        .collect();
    match estimate_sync(&envelope(sound), &envelope(delayed), MAX_LAG_US) {
        Ok(SyncResult::Aligned {
            shift_us,
            confidence,
        }) => {
            assert_eq!(shift_us, -2_500_000);
            assert!(confidence > 0.5);
        }
        other => panic!("expected an alignment, got {other:?}"),
    }
}

#[test]
fn refuses_to_pick_one_of_the_identical_beats_of_a_periodic_sound() {
    let pulses: Vec<f32> = (0..FRAMES)
        .map(|index| if index % 25 == 0 { 1.0 } else { 0.0 })
        .collect();
    assert_eq!(
        estimate_sync(&envelope(pulses.clone()), &envelope(pulses), MAX_LAG_US),
        Ok(SyncResult::Refused {
            reason: SyncRefusal::Ambiguous
        })
    );
}

#[test]
fn refuses_when_one_clip_has_no_sound() {
    let sound = envelope(noise(7, FRAMES));
    let silent = envelope(vec![0.0; FRAMES]);
    assert_eq!(
        estimate_sync(&sound, &silent, MAX_LAG_US),
        Ok(SyncResult::Refused {
            reason: SyncRefusal::Silent
        })
    );
}

#[test]
fn silence_ranges_keep_padding_on_sound_sides_and_skip_short_gaps() {
    let values: Vec<f32> = (0..300)
        .map(|index| match index {
            0..50 | 100..115 | 150..250 => 0.0,
            _ => SOUND,
        })
        .collect();
    let envelope = Envelope {
        start_us: 0,
        duration_us: 6_000_000,
        hop_us: HOP_US,
        values,
    };
    let settings = SilenceSettings {
        threshold_db: -40.0,
        min_silence_us: 500_000,
        padding_us: 100_000,
    };
    assert_eq!(
        detect_silences(&envelope, &settings),
        vec![range(0, 900_000), range(3_100_000, 4_900_000)]
    );
}

#[test]
fn cuts_each_silence_from_the_end_so_later_timing_stays_valid() {
    let ranges = [range(2_000_000, 2_500_000), range(4_000_000, 5_000_000)];
    let actual = plan(
        &[target(clip("clip-1", 1_000_000, 6_000_000))],
        &ranges,
        &[],
        &[],
    );
    assert_eq!(
        actual,
        json!({
            "status": "ready",
            "commands": [
                {"op": "split", "clipId": "clip-1", "atUs": 5_000_000},
                {"op": "trim", "clipId": "clip-1", "edge": "end", "deltaUs": -1_000_000, "mode": "ripple"},
                {"op": "split", "clipId": "clip-1", "atUs": 2_500_000},
                {"op": "trim", "clipId": "clip-1", "edge": "end", "deltaUs": -500_000, "mode": "ripple"}
            ]
        })
    );
}

#[test]
fn trims_a_leading_silence_so_the_clip_keeps_its_fade_and_transition() {
    let actual = plan(
        &[target(clip("clip-1", 1_000_000, 6_000_000))],
        &[range(1_000_000, 2_000_000)],
        &[],
        &[],
    );
    assert_eq!(
        actual,
        json!({
            "status": "ready",
            "commands": [
                {"op": "trim", "clipId": "clip-1", "edge": "start", "deltaUs": 1_000_000, "mode": "ripple"}
            ]
        })
    );
}

#[test]
fn moves_linked_clips_on_other_tracks_and_later_markers_by_the_removed_time() {
    let follower = CutFollower {
        clip: clip("audio-2", 10_000_000, 0),
        track_id: "track-a2".to_owned(),
        track_locked: false,
    };
    let markers = [
        Marker {
            id: "before".to_owned(),
            time_us: 1_500_000,
            ..Marker::default()
        },
        Marker {
            id: "after".to_owned(),
            time_us: 8_000_000,
            ..Marker::default()
        },
    ];
    let actual = plan(
        &[target(clip("clip-1", 1_000_000, 6_000_000))],
        &[range(2_000_000, 3_000_000)],
        &[follower],
        &markers,
    );
    assert_eq!(
        actual,
        json!({
            "status": "ready",
            "commands": [
                {"op": "split", "clipId": "clip-1", "atUs": 3_000_000},
                {"op": "trim", "clipId": "clip-1", "edge": "end", "deltaUs": -1_000_000, "mode": "ripple"},
                {"op": "moveClips", "moves": [{"clipId": "audio-2", "trackId": "track-a2", "startUs": 9_000_000}]},
                {"op": "updateMarker", "marker": {"id": "after", "timeUs": 7_000_000, "name": "", "colorArgb": 0}}
            ]
        })
    );
}

#[test]
fn refuses_when_the_whole_clip_is_silent() {
    let actual = plan(
        &[target(clip("clip-1", 1_000_000, 6_000_000))],
        &[range(1_000_000, 7_000_000)],
        &[],
        &[],
    );
    assert_eq!(
        actual,
        json!({"status": "refused", "reason": "nothingToKeep"})
    );
}

#[test]
fn planner_parses_the_wire_request_sent_by_the_kotlin_adapter() {
    let response = call(json!({
        "op": "planSilenceCuts",
        "targets": [{
            "clip": {"id": "clip-1", "startUs": 1_000_000, "durationUs": 6_000_000},
            "trackLocked": false
        }],
        "ranges": [{"startUs": 1_000_000, "endUs": 2_000_000}]
    }));
    assert_eq!(
        response,
        Ok(json!({
            "status": "ready",
            "commands": [
                {"op": "trim", "clipId": "clip-1", "edge": "start", "deltaUs": 1_000_000, "mode": "ripple"}
            ]
        }))
    );
}

#[test]
fn audio_peaks_and_decode_coverage_follow_the_speed_keys() {
    use framewell_core::audio_tools::sampling::{
        envelope_span, sample_envelope, source_peak_range,
    };
    use framewell_core::model::{Easing, Keyframe};

    let mut keyed = clip("ramp", 500_000, 600_000);
    keyed.source_in_us = 100_000;
    keyed.speed_keys = vec![
        Keyframe {
            value: 2.0,
            out_easing: Easing::Hold,
            ..Keyframe::default()
        },
        Keyframe {
            time_us: 300_000,
            value: 1.0,
            ..Keyframe::default()
        },
    ];
    let range = source_peak_range(&keyed, 100_000);
    assert_eq!((range.first, range.last), (1, 9));
    let peaks = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7];
    let span = envelope_span(&keyed, 100_000, 100_000, peaks.len());
    assert_eq!(span.duration_us, 400_000);
    assert_eq!(
        sample_envelope(&keyed, &peaks, 100_000, 100_000, 100_000),
        [0.2, 0.4, 0.6, 0.7]
    );
}
