use crate::model::{Clip, Us};
use crate::retime::{is_keyed, source_span, speed_curve};
use serde::Serialize;

const DECODE_SHORTFALL_TOLERANCE_US: Us = 100_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeakWindow {
    pub first: Us,
    pub last: Us,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvelopeSpan {
    pub start_us: Us,
    pub duration_us: Us,
}

pub fn source_peak_range(clip: &Clip, peak_hop_us: Us) -> PeakWindow {
    let source_end_us = clip.source_in_us + source_span(clip, clip.duration_us);
    PeakWindow {
        first: clip.source_in_us / peak_hop_us,
        last: (source_end_us + peak_hop_us - 1) / peak_hop_us - 1,
    }
}

pub fn envelope_span(
    clip: &Clip,
    origin_us: Us,
    peak_hop_us: Us,
    peak_count: usize,
) -> EnvelopeSpan {
    let decoded_end_us = origin_us + (peak_count as Us) * peak_hop_us;
    EnvelopeSpan {
        start_us: clip.start_us,
        duration_us: covered_duration_us(clip, decoded_end_us),
    }
}

pub fn sample_envelope(
    clip: &Clip,
    peaks: &[f32],
    origin_us: Us,
    peak_hop_us: Us,
    hop_us: Us,
) -> Vec<f32> {
    let span = envelope_span(clip, origin_us, peak_hop_us, peaks.len());
    let frames = ((span.duration_us + hop_us - 1) / hop_us).max(0) as usize;
    let curve = speed_curve(clip);
    let mut from_us = clip.source_in_us;
    (0..frames)
        .map(|frame| {
            let end = ((frame as Us + 1) * hop_us).min(clip.duration_us);
            let to_us = clip.source_in_us + curve.source_span(end);
            let peak = max_peak(peaks, origin_us, peak_hop_us, from_us, to_us);
            from_us = to_us;
            peak
        })
        .collect()
}

fn covered_duration_us(clip: &Clip, decoded_end_us: Us) -> Us {
    let source_us = decoded_end_us - clip.source_in_us;
    let covered = if is_keyed(clip) {
        speed_curve(clip).timeline_for_source(source_us)
    } else {
        (source_us as f64 / f64::from(clip.speed)) as Us
    };
    if covered >= clip.duration_us - DECODE_SHORTFALL_TOLERANCE_US {
        clip.duration_us
    } else {
        covered.max(0)
    }
}

fn max_peak(peaks: &[f32], origin_us: Us, peak_hop_us: Us, from_us: Us, to_us: Us) -> f32 {
    let first = ((from_us - origin_us) / peak_hop_us).max(0);
    let end = ((to_us - origin_us + peak_hop_us - 1) / peak_hop_us).max(first + 1);
    let len = peaks.len() as Us;
    let start = first.min(len) as usize;
    let stop = end.min(len) as usize;
    peaks[start..stop]
        .iter()
        .fold(0.0_f32, |maximum, &peak| maximum.max(peak))
}
