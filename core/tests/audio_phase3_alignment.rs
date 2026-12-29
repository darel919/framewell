use framewell_core::audio::compensate_latency;
use std::f64::consts::TAU;

const RATE: usize = 48_000;
const MARKER_FRAME: usize = 4_800;
const LATENCY_FRAMES: usize = 2_400;

fn marked_tone_stereo() -> Vec<f32> {
    let mut stereo = vec![0.0; 2 * MARKER_FRAME];
    for n in 0..RATE / 2 {
        let sample = (0.5 * (TAU * 1_000.0 * n as f64 / RATE as f64).sin()) as f32;
        stereo.extend([sample, sample]);
    }
    stereo
}

#[test]
fn compensated_recording_lines_the_tone_up_with_its_marker_within_10_ms() {
    let mut recorded = vec![0.0; 2 * LATENCY_FRAMES];
    recorded.extend(marked_tone_stereo());
    let aligned = compensate_latency(&recorded, 2, LATENCY_FRAMES);
    let onset_frame = aligned
        .iter()
        .position(|sample| sample.abs() > 0.01)
        .unwrap()
        / 2;
    let error_ms = (onset_frame as f64 - MARKER_FRAME as f64) * 1_000.0 / RATE as f64;
    assert!(
        error_ms.abs() <= 10.0,
        "tone onset {error_ms} ms from marker"
    );
}

#[test]
fn latency_longer_than_the_recording_yields_silence_of_the_same_length() {
    let aligned = compensate_latency(&[1.0; 100], 2, 1_000);
    assert_eq!(aligned, vec![0.0; 100]);
}
