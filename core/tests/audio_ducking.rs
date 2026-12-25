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
