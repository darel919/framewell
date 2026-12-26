use framewell_core::audio::{ducking_gain, envelope_db};
use framewell_core::model::Ducking;
use std::f64::consts::TAU;

const RATE: u32 = 48_000;
const WINDOW_MS: u32 = 10;
const WINDOW_FRAMES: usize = 480;
const TOTAL_MS: usize = 6_000;
const NARRATION_START: usize = 100;
const NARRATION_END: usize = 300;
const ATTACK_WINDOWS: usize = 8;
const RELEASE_WINDOWS: usize = 40;

fn sine(freq_hz: f64, amplitude: f32, frames: usize) -> Vec<f32> {
    (0..frames)
        .map(|n| amplitude * (TAU * freq_hz * n as f64 / f64::from(RATE)).sin() as f32)
        .collect()
}

fn total_frames() -> usize {
    TOTAL_MS * RATE as usize / 1_000
}

fn narration(amplitude: f32) -> Vec<f32> {
    let mut signal = vec![0.0; total_frames()];
    let (start, end) = (RATE as usize, 3 * RATE as usize);
    signal[start..end].copy_from_slice(&sine(800.0, amplitude, end - start));
    signal
}

fn rms(samples: &[f32]) -> f32 {
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
}

fn drop_fraction(gain: f32, ducking: &Ducking) -> f32 {
    let target = 10f32.powf(ducking.amount_db / 20.0);
    (1.0 - gain) / (1.0 - target)
}

#[test]
fn ducking_drops_music_by_the_set_amount_and_recovers_after_release() {
    let ducking = Ducking::default();
    let target = 10f32.powf(ducking.amount_db / 20.0);
    let gains = ducking_gain(
        &envelope_db(&narration(0.3), RATE, WINDOW_MS),
        WINDOW_MS,
        &ducking,
    );

    let attack = drop_fraction(gains[NARRATION_START + ATTACK_WINDOWS - 1], &ducking);
    assert!(
        (attack - (1.0 - (-1f32).exp())).abs() < 0.01,
        "drop after attack time {attack}"
    );

    let music = sine(440.0, 0.1, total_frames());
    let ducked: Vec<f32> = music
        .iter()
        .enumerate()
        .map(|(frame, sample)| sample * gains[frame / WINDOW_FRAMES])
        .collect();
    let held = 2 * RATE as usize..2 * RATE as usize + RATE as usize / 2;
    let held_db = 20.0 * (rms(&ducked[held.clone()]) / rms(&music[held])).log10();
    assert!(
        (held_db - ducking.amount_db).abs() < 0.05,
        "held music level {held_db} dB"
    );

    let recovered = (gains[NARRATION_END + RELEASE_WINDOWS - 1] - target) / (1.0 - target);
    assert!(
        (recovered - (1.0 - (-1f32).exp())).abs() < 0.01,
        "recovery after release time {recovered}"
    );
    let last = gains[gains.len() - 1];
    assert!((1.0 - last).abs() < 1e-3, "final gain {last}");
}

#[test]
fn silence_gap_shorter_than_release_keeps_the_music_ducked() {
    let mut signal = narration(0.3);
    let gap = 2 * RATE as usize..2 * RATE as usize + RATE as usize / 10;
    let last_gap_window = gap.end / WINDOW_FRAMES - 1;
    signal[gap].fill(0.0);
    let gains = ducking_gain(
        &envelope_db(&signal, RATE, WINDOW_MS),
        WINDOW_MS,
        &Ducking::default(),
    );
    let gap_end = gains[last_gap_window];
    assert!(
        gap_end < 0.5,
        "music came back to {gap_end} inside a 100 ms gap"
    );
}

#[test]
fn silent_or_missing_source_leaves_the_music_untouched() {
    let silent = envelope_db(&vec![0.0; total_frames()], RATE, WINDOW_MS);
    let gains = ducking_gain(&silent, WINDOW_MS, &Ducking::default());
    assert!(gains.iter().all(|gain| (gain - 1.0).abs() < 1e-6));
    assert!(ducking_gain(&[], WINDOW_MS, &Ducking::default()).is_empty());
}

#[test]
fn attack_and_release_longer_than_the_clip_stay_inside_the_duck_range() {
    let ducking = Ducking {
        attack_ms: 10_000.0,
        release_ms: 10_000.0,
        ..Ducking::default()
    };
    let target = 10f32.powf(ducking.amount_db / 20.0);
    let mut burst = sine(800.0, 0.3, 50 * RATE as usize / 1_000);
    burst.resize(2 * burst.len(), 0.0);
    let gains = ducking_gain(&envelope_db(&burst, RATE, WINDOW_MS), WINDOW_MS, &ducking);
    assert!(
        gains.iter().all(|gain| (target..=1.0).contains(gain)),
        "gains {gains:?}"
    );
    let deepest = gains.iter().copied().fold(1.0, f32::min);
    assert!(
        deepest > 0.9,
        "a clip shorter than the attack reached {deepest}"
    );
}

#[test]
fn quiet_narration_below_threshold_leaves_music_untouched() {
    let gains = ducking_gain(
        &envelope_db(&narration(0.01), RATE, WINDOW_MS),
        WINDOW_MS,
        &Ducking::default(),
    );
    assert!(
        gains.iter().all(|gain| (gain - 1.0).abs() < 1e-6),
        "gains dipped below unity"
    );
}

#[test]
fn ducking_samples_the_source_curve_across_a_speed_change() {
    use framewell_core::render::ducking::curve::{CurveRequest, source_db};
    use framewell_core::render::requests::call;
    use serde_json::json;

    let sources = call(json!({
        "op": "duckingSources", "sourceTrackId": "voice",
        "project": {
            "activeSequenceId": "seq",
            "media": [{"id": "m", "kind": "audio"}],
            "sequences": [{"id": "seq", "tracks": [{
                "id": "voice", "kind": "audio", "clips": [{
                    "mediaId": "m", "durationUs": 40_000, "sourceInUs": 10_000,
                    "speedKeys": [
                        {"value": 2.0, "outEasing": "hold"},
                        {"timeUs": 20_000, "value": 1.0}
                    ]
                }]
            }]}]
        }
    }))
    .expect("ducking sources");
    let request: CurveRequest = serde_json::from_value(json!({
        "ducking": {}, "durationUs": 40_000, "sources": sources,
        "envelopes": [[0, -1, -2, -3, -4, -5, -6]]
    }))
    .expect("curve request");
    assert_eq!(source_db(&request), [-1.0, -3.0, -5.0, -6.0]);
}
