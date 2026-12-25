use crate::model::{Clip, Us};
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
    let source_end_us = clip.source_in_us + scaled(clip.duration_us, clip.speed);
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
    (0..frames)
        .map(|frame| {
            let from_us = source_us_at(clip, (frame as Us) * hop_us);
            let to_us = source_us_at(clip, (frame as Us + 1) * hop_us);
            max_peak(peaks, origin_us, peak_hop_us, from_us, to_us)
        })
        .collect()
}

fn scaled(us: Us, speed: f32) -> Us {
    (us as f64 * f64::from(speed)) as Us
}

fn covered_duration_us(clip: &Clip, decoded_end_us: Us) -> Us {
    let covered = ((decoded_end_us - clip.source_in_us) as f64 / f64::from(clip.speed)) as Us;
    if covered >= clip.duration_us - DECODE_SHORTFALL_TOLERANCE_US {
        clip.duration_us
    } else {
        covered.max(0)
    }
}

fn source_us_at(clip: &Clip, local_us: Us) -> Us {
    clip.source_in_us + scaled(local_us.min(clip.duration_us), clip.speed)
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
