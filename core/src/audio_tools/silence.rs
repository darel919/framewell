use super::envelope::Envelope;
use super::range::TimeRange;
use crate::model::Us;
use serde::Deserialize;

const DECIBEL_DIVISOR: f32 = 20.0;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SilenceSettings {
    pub threshold_db: f32,
    pub min_silence_us: Us,
    pub padding_us: Us,
}

pub fn detect_silences(envelope: &Envelope, settings: &SilenceSettings) -> Vec<TimeRange> {
    let threshold = threshold_amplitude(settings.threshold_db);
    let mut ranges = Vec::new();
    let mut frame = 0;
    while frame < envelope.values.len() {
        let end = silent_run_end(&envelope.values, frame, threshold);
        if end > frame {
            ranges.extend(silence_range(envelope, frame, end, settings));
        }
        frame = end.max(frame + 1);
    }
    ranges
}

fn threshold_amplitude(threshold_db: f32) -> f32 {
    let exponent = threshold_db / DECIBEL_DIVISOR;
    10_f64.powf(f64::from(exponent)) as f32
}

fn silent_run_end(values: &[f32], from: usize, threshold: f32) -> usize {
    from + values[from..]
        .iter()
        .take_while(|&&value| value < threshold)
        .count()
}

fn silence_range(
    envelope: &Envelope,
    from: usize,
    to: usize,
    settings: &SilenceSettings,
) -> Option<TimeRange> {
    let start_us = envelope.start_us + (from as Us) * envelope.hop_us;
    let end_us = envelope
        .end_us()
        .min(envelope.start_us + (to as Us) * envelope.hop_us);
    if end_us - start_us < settings.min_silence_us {
        return None;
    }
    let trimmed_start = if start_us > envelope.start_us {
        start_us + settings.padding_us
    } else {
        start_us
    };
    let trimmed_end = if end_us < envelope.end_us() {
        end_us - settings.padding_us
    } else {
        end_us
    };
    (trimmed_end > trimmed_start).then_some(TimeRange {
        start_us: trimmed_start,
        end_us: trimmed_end,
    })
}
