use framewell_core::audio::{
    EffectChain, detect_beats, ducking_gain, envelope_db, integrated_lufs, soft_limit,
    waveform_peaks,
};
use framewell_core::model::{AudioEffect, Ducking};
use std::f64::consts::TAU;

const RATE: u32 = 48_000;
const BLOCK: usize = 512;

fn sine(freq_hz: f64, amplitude: f32, frames: usize) -> Vec<f32> {
    (0..frames)
        .map(|n| amplitude * (TAU * freq_hz * n as f64 / f64::from(RATE)).sin() as f32)
        .collect()
}

fn stereo(mono: &[f32]) -> Vec<f32> {
    mono.iter().flat_map(|&sample| [sample, sample]).collect()
}

fn tail(stereo: &[f32], from_frame: usize) -> &[f32] {
    &stereo[2 * from_frame..]
}

fn rms(samples: &[f32]) -> f32 {
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |max, s| max.max(s.abs()))
}

fn gain_db(output: &[f32], input: &[f32]) -> f32 {
    20.0 * (rms(output) / rms(input)).log10()
}

fn run_chain(effects: &[AudioEffect], input: &[f32]) -> Vec<f32> {
    let mut output = input.to_vec();
    EffectChain::new(effects, RATE).process(&mut output);
    output
}

fn assert_send<T: Send>() {}

#[test]
fn envelope_db_reports_rms_per_window() {
    let mut mono = vec![0.5; 480];
    mono.extend(vec![0.0; 480]);
    let envelope = envelope_db(&mono, RATE, 10);
    assert_eq!(envelope.len(), 2);
    assert!((envelope[0] - (-6.0206)).abs() < 0.01);
    assert_eq!(envelope[1], -120.0);
}

#[test]
fn ducking_gain_attacks_and_releases_around_the_threshold() {
    let mut source = vec![-10.0; 100];
    source.extend(vec![-60.0; 1000]);
    let gains = ducking_gain(&source, 10, &Ducking::default());
    let reduced = 10f32.powf(-12.0 / 20.0);
    assert!(gains[0] > 0.9, "attack must be gradual, got {}", gains[0]);
    assert!(
        (gains[99] - reduced).abs() < 0.01,
        "ducked gain {}",
        gains[99]
    );
    assert!(
        (gains[1099] - 1.0).abs() < 0.01,
        "released gain {}",
        gains[1099]
    );
}

#[test]
fn integrated_lufs_reads_bs1770_reference_tone() {
    let amplitude = 10f32.powf(-23.0 / 20.0);
    let reference = stereo(&sine(1_000.0, amplitude, 10 * RATE as usize));
    let lufs = integrated_lufs(&reference, RATE);
    assert!((lufs + 23.0).abs() < 0.1, "lufs {lufs}");
}

#[test]
fn integrated_lufs_relative_gate_drops_much_quieter_passages() {
    let loud = stereo(&sine(1_000.0, 10f32.powf(-23.0 / 20.0), 20 * RATE as usize));
    let quiet = stereo(&sine(1_000.0, 0.01, 20 * RATE as usize));
    let mut mixed = loud.clone();
    mixed.extend(&quiet);
    let delta = (integrated_lufs(&mixed, RATE) - integrated_lufs(&loud, RATE)).abs();
    assert!(
        delta < 0.1,
        "quiet passage changed the reading by {delta} LU"
    );
}

#[test]
fn integrated_lufs_of_silence_is_finite_floor() {
    assert_eq!(integrated_lufs(&vec![0.0; 2 * RATE as usize], RATE), -70.0);
    assert_eq!(integrated_lufs(&[], RATE), -70.0);
}

#[test]
fn detect_beats_recovers_120_bpm_click_track() {
    let mut mono = vec![0.0; 10 * RATE as usize];
    let click = sine(1_000.0, 0.8, 480);
    for beat in 0..20 {
        let start = beat * RATE as usize / 2;
        mono[start..start + click.len()].copy_from_slice(&click);
    }
    let beats = detect_beats(&mono, RATE);
    assert_eq!(beats.len(), 20, "{beats:?}");
    for pair in beats.windows(2) {
        assert!(
            ((pair[1] - pair[0]) - 500_000).abs() <= 30_000,
            "spacing {:?}",
            pair
        );
    }
}

#[test]
fn detect_beats_is_empty_for_silence_and_unrhythmic_noise() {
    assert!(detect_beats(&vec![0.0; RATE as usize], RATE).is_empty());
    let mut state = 1_u32;
    let noise: Vec<f32> = (0..5 * RATE as usize)
        .map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 8) as f32 / (1 << 23) as f32 - 1.0
        })
        .collect();
    assert!(detect_beats(&noise, RATE).is_empty());
}

#[test]
fn waveform_peaks_keep_largest_magnitude_per_bucket() {
    assert_eq!(
        waveform_peaks(&[0.1, -0.5, 0.2, 0.3, 0.9], 4),
        vec![0.5, 0.9]
    );
}

#[test]
fn soft_limit_is_transparent_below_knee_and_bounded_above() {
    let mut samples = [0.25, -0.5, 3.0, -3.0, f32::INFINITY, f32::NAN];
    soft_limit(&mut samples);
    assert_eq!(samples[0], 0.25);
    assert_eq!(samples[1], -0.5);
    assert!(samples[2] > 0.9 && samples[2] <= 1.0, "{}", samples[2]);
    assert!(samples[3] < -0.9 && samples[3] >= -1.0, "{}", samples[3]);
    assert_eq!(samples[4], 1.0);
    assert_eq!(samples[5], 0.0);
}

#[test]
fn zero_mix_and_zero_drive_pass_audio_through_unchanged() {
    let effects = [
        AudioEffect::Delay {
            time_ms: 120.0,
            feedback: 0.5,
            mix: 0.0,
        },
        AudioEffect::Chorus {
            rate_hz: 1.5,
            depth_ms: 4.0,
            mix: 0.0,
        },
        AudioEffect::Flanger {
            rate_hz: 0.3,
            depth_ms: 2.0,
            feedback: 0.6,
            mix: 0.0,
        },
        AudioEffect::Reverb {
            room: 0.8,
            mix: 0.0,
        },
        AudioEffect::Distortion {
            drive: 1.0,
            mix: 0.0,
        },
    ];
    let input = stereo(&sine(440.0, 0.4, 4_096));
    assert_eq!(run_chain(&effects, &input), input);
    let clean_drive = [AudioEffect::Distortion {
        drive: 0.0,
        mix: 1.0,
    }];
    assert_eq!(run_chain(&clean_drive, &input), input);
}

#[test]
fn chain_output_does_not_depend_on_block_size() {
    let effects = [
        AudioEffect::Eq {
            low_db: 6.0,
            mid_db: -4.0,
            high_db: 3.0,
        },
        AudioEffect::Compressor {
            threshold_db: -24.0,
            ratio: 3.0,
            attack_ms: 5.0,
            release_ms: 80.0,
            makeup_db: 2.0,
        },
        AudioEffect::Reverb {
            room: 0.6,
            mix: 0.3,
        },
        AudioEffect::Chorus {
            rate_hz: 0.8,
            depth_ms: 3.0,
            mix: 0.5,
        },
        AudioEffect::Denoise {
            tonal_hz: 60.0,
            rumble_cutoff_hz: 30.0,
            broadband: 0.0,
        },
    ];
    let input = stereo(&sine(220.0, 0.5, 20_000));
    let whole = run_chain(&effects, &input);
    let mut chain = EffectChain::new(&effects, RATE);
    let mut blocked = input.clone();
    for block in blocked.chunks_mut(BLOCK) {
        chain.process(block);
    }
    assert_eq!(whole, blocked);
}

#[test]
fn delay_repeats_the_input_after_its_time() {
    let mut input = vec![0.0; 2 * 2_000];
    input[0] = 1.0;
    input[1] = 1.0;
    let effects = [AudioEffect::Delay {
        time_ms: 10.0,
        feedback: 0.0,
        mix: 1.0,
    }];
    let output = run_chain(&effects, &input);
    let echo_frame = 480;
    assert!(output[0].abs() < 1e-6);
    assert!(
        (output[2 * echo_frame] - 1.0).abs() < 1e-5,
        "{}",
        output[2 * echo_frame]
    );
}

#[test]
fn reverb_rings_after_an_impulse_and_decays() {
    let frames = 4 * RATE as usize;
    let mut input = vec![0.0; 2 * frames];
    input[0] = 1.0;
    input[1] = 1.0;
    let output = run_chain(
        &[AudioEffect::Reverb {
            room: 0.5,
            mix: 1.0,
        }],
        &input,
    );
    let early = rms(&tail(&output, 4_800)[..9_600]);
    let late = rms(&tail(&output, 96_000)[..9_600]);
    assert!(early > 0.0 && late > 0.0, "early {early}, late {late}");
    assert!(late < early * 1e-2, "early {early}, late {late}");
}

#[test]
fn compressor_applies_its_ratio_above_threshold() {
    let effects = [AudioEffect::Compressor {
        threshold_db: -20.0,
        ratio: 4.0,
        attack_ms: 1.0,
        release_ms: 50.0,
        makeup_db: 0.0,
    }];
    let input = vec![0.5; 2 * RATE as usize];
    let output = run_chain(&effects, &input);
    let reduction_db = -gain_db(
        tail(&output, RATE as usize / 2),
        tail(&input, RATE as usize / 2),
    );
    assert!(
        (reduction_db - 10.5).abs() < 0.1,
        "reduction {reduction_db} dB"
    );
}

#[test]
fn equalizer_low_shelf_boosts_bass_and_leaves_treble() {
    let effects = [AudioEffect::Eq {
        low_db: 12.0,
        mid_db: 0.0,
        high_db: 0.0,
    }];
    let bass = stereo(&sine(60.0, 0.1, 2 * RATE as usize));
    let treble = stereo(&sine(8_000.0, 0.1, 2 * RATE as usize));
    let bass_gain = gain_db(
        tail(&run_chain(&effects, &bass), 24_000),
        tail(&bass, 24_000),
    );
    let treble_gain = gain_db(
        tail(&run_chain(&effects, &treble), 24_000),
        tail(&treble, 24_000),
    );
    assert!(
        bass_gain > 10.0 && bass_gain < 12.5,
        "bass gain {bass_gain} dB"
    );
    assert!(treble_gain.abs() < 0.5, "treble gain {treble_gain} dB");
}

#[test]
fn distortion_saturates_full_scale_within_unity() {
    let input = stereo(&sine(100.0, 1.0, 4_800));
    let output = run_chain(
        &[AudioEffect::Distortion {
            drive: 1.0,
            mix: 1.0,
        }],
        &input,
    );
    assert!(peak(&output) <= 1.0 + 1e-5, "peak {}", peak(&output));
    assert!(peak(&output) > 0.99, "peak {}", peak(&output));
}

#[test]
fn denoise_notch_suppresses_tonal_hum() {
    let hum = stereo(&sine(50.0, 0.5, 2 * RATE as usize));
    let effects = [AudioEffect::Denoise {
        tonal_hz: 50.0,
        rumble_cutoff_hz: 0.0,
        broadband: 0.0,
    }];
    let output = run_chain(&effects, &hum);
    let residual = rms(tail(&output, 24_000)) / rms(tail(&hum, 24_000));
    assert!(residual < 0.05, "residual ratio {residual}");
}

#[test]
fn denoise_high_pass_removes_rumble_and_keeps_voice_band() {
    let effects = [AudioEffect::Denoise {
        tonal_hz: 0.0,
        rumble_cutoff_hz: 80.0,
        broadband: 0.0,
    }];
    let rumble = stereo(&sine(20.0, 0.5, 2 * RATE as usize));
    let voice = stereo(&sine(1_000.0, 0.5, 2 * RATE as usize));
    let rumble_ratio =
        rms(tail(&run_chain(&effects, &rumble), 24_000)) / rms(tail(&rumble, 24_000));
    let voice_ratio = rms(tail(&run_chain(&effects, &voice), 24_000)) / rms(tail(&voice, 24_000));
    assert!(rumble_ratio < 0.1, "rumble ratio {rumble_ratio}");
    assert!(voice_ratio > 0.95, "voice ratio {voice_ratio}");
}

#[test]
fn broadband_gate_reduces_quiet_noise_and_preserves_loud_tone_across_blocks() {
    let effects = [AudioEffect::Denoise {
        tonal_hz: 0.0,
        rumble_cutoff_hz: 0.0,
        broadband: 1.0,
    }];
    let noise = stereo(&sine(5_000.0, 0.005, RATE as usize));
    let tone = stereo(&sine(1_000.0, 0.5, RATE as usize));
    let quiet_out = run_chain(&effects, &noise);
    let tone_out = run_chain(&effects, &tone);
    assert!(rms(tail(&quiet_out, 24_000)) < rms(tail(&noise, 24_000)) * 0.5);
    assert!(rms(tail(&tone_out, 24_000)) > rms(tail(&tone, 24_000)) * 0.9);
    let mut blocked = noise.clone();
    let mut chain = EffectChain::new(&effects, RATE);
    for block in blocked.chunks_mut(BLOCK) {
        chain.process(block);
    }
    assert_eq!(quiet_out, blocked);
}

#[test]
fn chain_output_stays_finite_under_extreme_parameters() {
    assert_send::<EffectChain>();
    let effects = [
        AudioEffect::Eq {
            low_db: f32::INFINITY,
            mid_db: f32::NAN,
            high_db: 1e9,
        },
        AudioEffect::Compressor {
            threshold_db: f32::NAN,
            ratio: f32::INFINITY,
            attack_ms: -1.0,
            release_ms: f32::NAN,
            makeup_db: 1e6,
        },
        AudioEffect::Reverb {
            room: f32::INFINITY,
            mix: f32::NAN,
        },
        AudioEffect::Delay {
            time_ms: 1e9,
            feedback: f32::INFINITY,
            mix: 1.0,
        },
        AudioEffect::Chorus {
            rate_hz: f32::NAN,
            depth_ms: 1e9,
            mix: 1.0,
        },
        AudioEffect::Flanger {
            rate_hz: 1e9,
            depth_ms: f32::NAN,
            feedback: 1e9,
            mix: 1.0,
        },
        AudioEffect::Distortion {
            drive: f32::INFINITY,
            mix: 1.0,
        },
        AudioEffect::Denoise {
            tonal_hz: f32::INFINITY,
            rumble_cutoff_hz: f32::NAN,
            broadband: 0.0,
        },
    ];
    for rate in [0, RATE, u32::MAX] {
        let mut input = stereo(&sine(300.0, 1.0, 48_000));
        input[100] = f32::NAN;
        input[101] = f32::INFINITY;
        let mut chain = EffectChain::new(&effects, rate);
        for block in input.chunks_mut(BLOCK) {
            chain.process(block);
            assert!(block.iter().all(|sample| sample.is_finite()), "rate {rate}");
        }
    }
}
