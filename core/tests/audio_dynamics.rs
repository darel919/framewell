use framewell_core::audio::EffectChain;
use framewell_core::model::AudioEffect;
use std::f64::consts::{PI, TAU};

const RATE: u32 = 48_000;
const LATENCY_FRAMES: usize = 120;
const CEILING: f32 = 0.891_250_9;

fn limiter() -> AudioEffect {
    AudioEffect::Limiter {
        ceiling_db: -1.0,
        release_ms: 50.0,
    }
}

fn width(width: f32) -> AudioEffect {
    AudioEffect::StereoWidth { width }
}

fn sine(freq_hz: f64, phase: f64, amplitude: f32, frames: usize) -> Vec<f32> {
    (0..frames)
        .map(|n| {
            let angle = TAU * freq_hz * n as f64 / f64::from(RATE) + phase;
            amplitude * angle.sin() as f32
        })
        .collect()
}

fn stereo(mono: &[f32]) -> Vec<f32> {
    mono.iter().flat_map(|&sample| [sample, sample]).collect()
}

fn frames_of(samples: &[f32], from: usize, count: usize) -> &[f32] {
    &samples[2 * from..2 * (from + count)]
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |max, s| max.max(s.abs()))
}

fn run_chain(effects: &[AudioEffect], input: &[f32]) -> Vec<f32> {
    let mut output = input.to_vec();
    EffectChain::new(effects, RATE).process(&mut output);
    output
}

#[test]
fn limiter_passes_silence_as_silence() {
    let input = vec![0.0; 2 * RATE as usize];
    let output = run_chain(&[limiter()], &input);
    assert!(output.iter().all(|&sample| sample == 0.0));
}

#[test]
fn limiter_is_transparent_below_ceiling_after_its_latency() {
    let input = stereo(&sine(1_000.0, 0.0, 0.5, 2 * RATE as usize));
    let output = run_chain(&[limiter()], &input);
    for (out, expected) in output[2 * LATENCY_FRAMES..].iter().zip(&input) {
        assert!((out - expected).abs() < 1e-6, "{out} vs {expected}");
    }
}

#[test]
fn limiter_pulls_an_impulse_down_to_the_ceiling_at_its_latency() {
    let mut input = vec![0.0; 2 * 4_096];
    input[0] = 2.0;
    input[1] = 2.0;
    let output = run_chain(&[limiter()], &input);
    let at_peak = frames_of(&output, LATENCY_FRAMES, 1);
    assert!((at_peak[0] - CEILING).abs() < 1e-4, "left {}", at_peak[0]);
    assert!((at_peak[1] - CEILING).abs() < 1e-4, "right {}", at_peak[1]);
    assert!(peak(&output) <= CEILING + 1e-4, "peak {}", peak(&output));
}

#[test]
fn limiter_holds_clipped_overdriven_input_under_the_ceiling() {
    let clipped: Vec<f32> = sine(440.0, 0.0, 1.6, 2 * RATE as usize)
        .iter()
        .map(|sample| sample.clamp(-1.0, 1.0))
        .collect();
    let input = stereo(&clipped);
    let output = run_chain(&[limiter()], &input);
    assert!(peak(&output) <= CEILING + 1e-4, "peak {}", peak(&output));
    let steady = frames_of(&output, RATE as usize, RATE as usize / 2);
    assert!(peak(steady) > CEILING - 0.01, "steady {}", peak(steady));
}

#[test]
fn limiter_reacts_to_intersample_peaks_that_sample_peaks_miss() {
    let frames = 2 * RATE as usize;
    let input = stereo(&sine(RATE as f64 / 4.0, PI / 4.0, 1.0, frames));
    let output = run_chain(&[limiter()], &input);
    let window = RATE as usize / 2;
    let start = RATE as usize;
    let gain = peak(frames_of(&output, start, window))
        / peak(frames_of(&input, start - LATENCY_FRAMES, window));
    assert!(
        (gain - CEILING).abs() < 0.01,
        "steady gain {gain}, expected {CEILING}"
    );
}

#[test]
fn stereo_width_scales_the_side_signal_around_the_mid() {
    for (amount, expected) in [(0.0, [0.5, 0.5]), (1.0, [1.0, 0.0]), (2.0, [1.5, -0.5])] {
        let output = run_chain(&[width(amount)], &[1.0, 0.0]);
        assert!(
            (output[0] - expected[0]).abs() < 1e-6 && (output[1] - expected[1]).abs() < 1e-6,
            "width {amount}: {output:?}"
        );
    }
}

#[test]
fn stereo_width_is_transparent_at_unity_and_silent_on_silence() {
    let left = sine(440.0, 0.0, 0.5, 4_096);
    let right = sine(660.0, 0.3, 0.2, 4_096);
    let input: Vec<f32> = left
        .iter()
        .zip(&right)
        .flat_map(|(&l, &r)| [l, r])
        .collect();
    let output = run_chain(&[width(1.0)], &input);
    for (out, expected) in output.iter().zip(&input) {
        assert!((out - expected).abs() < 1e-6, "{out} vs {expected}");
    }
    let silent = run_chain(&[width(2.0)], &vec![0.0; 8_192]);
    assert!(silent.iter().all(|&sample| sample == 0.0));
}
