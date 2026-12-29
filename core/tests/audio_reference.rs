use framewell_core::audio::EffectChain;
use framewell_core::model::AudioEffect;
use std::f64::consts::TAU;

const RATE: u32 = 48_000;

fn stereo(mono: &[f32]) -> Vec<f32> {
    mono.iter().flat_map(|&sample| [sample, sample]).collect()
}

fn run_chain(effects: &[AudioEffect], input: &[f32]) -> Vec<f32> {
    let mut output = input.to_vec();
    EffectChain::new(effects, RATE).process(&mut output);
    output
}

fn tones(frequencies: &[f64], amplitude: f64, frames: usize) -> Vec<f32> {
    (0..frames)
        .map(|n| {
            frequencies
                .iter()
                .map(|&freq| amplitude * (TAU * freq * n as f64 / f64::from(RATE)).sin())
                .sum::<f64>() as f32
        })
        .collect()
}

fn reference_peaking(input: &[f32], gain_db: f64, freq_hz: f64, q: f64) -> Vec<f64> {
    let a = 10f64.powf(gain_db / 40.0);
    let w = TAU * freq_hz / f64::from(RATE);
    let (cos, alpha) = (w.cos(), w.sin() / (2.0 * q));
    let b = [1.0 + alpha * a, -2.0 * cos, 1.0 - alpha * a];
    let den = [1.0 + alpha / a, -2.0 * cos, 1.0 - alpha / a];
    let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
    input
        .iter()
        .map(|&sample| {
            let x = f64::from(sample);
            let y = (b[0] * x + b[1] * x1 + b[2] * x2 - den[1] * y1 - den[2] * y2) / den[0];
            (x2, x1, y2, y1) = (x1, x, y1, y);
            y
        })
        .collect()
}

fn max_delay_error(
    effect: AudioEffect,
    base_samples: f64,
    depth_samples: f64,
    rate_hz: f64,
) -> f64 {
    let frames = RATE as usize;
    let ramp: Vec<f32> = (0..frames)
        .flat_map(|n| {
            let sample = n as f32 / RATE as f32;
            [sample, sample]
        })
        .collect();
    let output = run_chain(&[effect], &ramp);
    (1_000..frames)
        .map(|n| {
            let lfo = (TAU * rate_hz * n as f64 / f64::from(RATE)).sin();
            let expected = base_samples + depth_samples * lfo;
            let measured = n as f64 - f64::from(output[2 * n]) * f64::from(RATE);
            (measured - expected).abs()
        })
        .fold(0.0, f64::max)
}

#[test]
fn equalizer_peaking_band_matches_reference_biquad_response() {
    let mono = tones(&[150.0, 1_000.0, 4_000.0], 0.2, RATE as usize);
    let mut output = stereo(&mono);
    EffectChain::new(
        &[AudioEffect::Eq {
            low_db: 0.0,
            mid_db: 9.0,
            high_db: 0.0,
        }],
        RATE,
    )
    .process(&mut output);
    let expected = reference_peaking(&mono, 9.0, 1_000.0, 1.0);
    let worst = output
        .as_chunks::<2>()
        .0
        .iter()
        .zip(&expected)
        .flat_map(|(frame, reference)| {
            frame
                .iter()
                .map(move |&s| (f64::from(s) - *reference).abs())
        })
        .fold(0.0, f64::max);
    assert!(worst < 1e-5, "max deviation from reference biquad {worst}");
}

#[test]
fn chorus_sweeps_a_15ms_delay_sinusoidally_at_its_rate() {
    let error = max_delay_error(
        AudioEffect::Chorus {
            rate_hz: 2.0,
            depth_ms: 2.0,
            mix: 1.0,
        },
        720.0,
        96.0,
        2.0,
    );
    assert!(error < 0.05, "max delay error {error} samples");
}

#[test]
fn flanger_sweeps_a_3ms_delay_sinusoidally_at_its_rate() {
    let error = max_delay_error(
        AudioEffect::Flanger {
            rate_hz: 0.5,
            depth_ms: 1.5,
            feedback: 0.0,
            mix: 1.0,
        },
        144.0,
        72.0,
        0.5,
    );
    assert!(error < 0.05, "max delay error {error} samples");
}
