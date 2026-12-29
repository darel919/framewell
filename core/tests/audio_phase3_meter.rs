use framewell_core::audio::measure_level;
use std::f64::consts::TAU;

const RATE: usize = 48_000;

fn tone(amplitude: f64) -> Vec<f32> {
    (0..RATE)
        .map(|n| (amplitude * (TAU * 1_000.0 * n as f64 / RATE as f64).sin()) as f32)
        .collect()
}

#[test]
fn level_reading_reports_peak_and_rms_of_a_half_scale_tone() {
    let reading = measure_level(&tone(0.5));
    let expected_peak = 20.0 * 0.5f64.log10();
    let expected_rms = 20.0 * (0.5 / 2f64.sqrt()).log10();
    assert!(
        (f64::from(reading.peak_dbfs) - expected_peak).abs() < 0.01,
        "peak {}",
        reading.peak_dbfs
    );
    assert!(
        (f64::from(reading.rms_dbfs) - expected_rms).abs() < 0.01,
        "rms {}",
        reading.rms_dbfs
    );
    assert!(!reading.clipping);
}

#[test]
fn samples_above_zero_dbfs_raise_the_clip_warning_but_full_scale_does_not() {
    assert!(measure_level(&[0.2, -1.2, 0.5]).clipping);
    assert!(!measure_level(&[0.2, -1.0, 0.5]).clipping);
}
