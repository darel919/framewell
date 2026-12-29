use framewell_core::color::autocorrect::{Outcome, Warning, analysis_support, analyze};
use framewell_core::model::{AutoCorrection, ColourSignal};
use serde_json::json;
use std::collections::BTreeSet;

const TOLERANCE: f32 = 0.01;

#[test]
fn dark_footage_is_brightened_without_colour_shift() {
    let (correction, warnings) = expect_correction(analyze(&[gray_ramp(0.04, 0.22)]));
    let graded = grade(&correction, [0.13; 3]);

    assert!(
        graded[0] > 0.13 + 0.1,
        "expected brightening, got {graded:?}"
    );
    assert!(spread(graded) < 0.001, "channels diverged: {graded:?}");
    assert!(warnings.contains(&Warning::LowLight));
}

#[test]
fn blue_cast_is_pulled_toward_neutral_on_midtones() {
    let (correction, _) = expect_correction(analyze(&[blue_cast_ramp()]));
    let graded = grade(&correction, [0.4, 0.4, 0.6]);

    assert!(
        (graded[2] - graded[0]).abs() < 0.02,
        "blue still differs from red: {graded:?}"
    );
    assert!(
        (graded[1] - graded[0]).abs() < 0.02,
        "green differs from red: {graded:?}"
    );
}

#[test]
fn balanced_neutral_footage_stays_nearly_unchanged() {
    let (correction, warnings) = expect_correction(analyze(&[gray_ramp(0.02, 0.97)]));

    for lift in correction.lift {
        assert_near(0.0, lift);
    }
    for gain in correction.gain {
        assert_near(1.0, gain);
    }
    for gamma in correction.gamma {
        assert_near(1.0, gamma);
    }
    assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");
}

#[test]
fn all_black_frames_produce_no_correction() {
    assert_eq!(analyze(&[vec![0; 64]]), Outcome::NoSignal);
}

fn expect_correction(outcome: Outcome) -> (AutoCorrection, BTreeSet<Warning>) {
    match outcome {
        Outcome::Corrected {
            correction,
            warnings,
        } => (correction, warnings),
        other => panic!("expected a correction, was {other:?}"),
    }
}

fn gray_ramp(low: f32, high: f32) -> Vec<u32> {
    (0..256)
        .map(|index| {
            let value = low + (high - low) * index as f32 / 255.0;
            argb(value, value, value)
        })
        .collect()
}

fn blue_cast_ramp() -> Vec<u32> {
    (0..256)
        .map(|index| {
            let value = 0.2 + 0.4 * index as f32 / 255.0;
            argb(value, value, 1.5 * value)
        })
        .collect()
}

fn argb(red: f32, green: f32, blue: f32) -> u32 {
    0xFF00_0000 | (channel(red) << 16) | (channel(green) << 8) | channel(blue)
}

fn channel(value: f32) -> u32 {
    (value * 255.0).round().clamp(0.0, 255.0) as u32
}

fn grade(correction: &AutoCorrection, rgb: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|index| {
        let value = rgb[index];
        let lifted = correction.gain[index] * (value + correction.lift[index] * (1.0 - value));
        lifted
            .max(0.0)
            .powf(1.0 / correction.gamma[index])
            .clamp(0.0, 1.0)
    })
}

fn spread(values: [f32; 3]) -> f32 {
    let max = values.into_iter().fold(f32::MIN, f32::max);
    let min = values.into_iter().fold(f32::MAX, f32::min);
    max - min
}

fn assert_near(expected: f32, actual: f32) {
    assert!(
        (expected - actual).abs() <= TOLERANCE,
        "expected {expected} within {TOLERANCE} but was {actual}",
    );
}

#[test]
fn hdr_sources_are_refused_for_auto_colour_until_qualified() {
    let hdr = ColourSignal {
        primaries: Some(9),
        transfer: Some(16),
        matrix: Some(9),
        full_range: Some(false),
        ..ColourSignal::default()
    };
    let sdr = ColourSignal {
        primaries: Some(1),
        transfer: Some(1),
        matrix: Some(1),
        full_range: Some(false),
        ..ColourSignal::default()
    };
    assert_eq!(
        serde_json::to_value(analysis_support(Some(hdr))).expect("serializes"),
        json!({"status": "unsupported", "reason": "hdrNotQualified"}),
    );
    assert_eq!(
        serde_json::to_value(analysis_support(Some(sdr))).expect("serializes"),
        json!({"status": "supported"}),
    );
}

#[test]
fn unresolved_and_unrecognized_signals_are_not_auto_colour_inputs() {
    let unknown = ColourSignal {
        primaries: Some(1),
        transfer: Some(2),
        matrix: Some(1),
        full_range: Some(false),
    };
    for signal in [None, Some(unknown)] {
        assert_eq!(
            serde_json::to_value(analysis_support(signal)).expect("serializes"),
            json!({"status": "unsupported", "reason": "inputNotQualified"}),
        );
    }
}
