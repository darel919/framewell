use super::sources::Source;
use super::window::{SILENCE_DB, Window, window};
use crate::model::{Ducking, Keyframe, Us};
use crate::retime::SpeedCurve;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurveRequest {
    ducking: Ducking,
    duration_us: Us,
    sources: Vec<Span>,
    envelopes: Vec<Vec<Option<f32>>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Span {
    start_us: Us,
    end_us: Us,
    source_in_us: Us,
    speed: f32,
    #[serde(default)]
    speed_keys: Vec<Keyframe>,
}

pub fn curve(request: CurveRequest) -> Vec<f32> {
    let window = window();
    let source_db = source_db(&request);
    crate::audio::ducking_gain(&source_db, window.window_ms, &request.ducking)
}

impl Span {
    pub fn of(source: &Source, source_in_us: Us) -> Self {
        Self {
            start_us: source.start_us,
            end_us: source.end_us,
            source_in_us,
            speed: source.speed,
            speed_keys: source.speed_keys.clone(),
        }
    }
}

pub fn source_db(request: &CurveRequest) -> Vec<f32> {
    let measured = request
        .sources
        .iter()
        .zip(&request.envelopes)
        .map(|(span, envelope)| (span, envelope.as_slice()));
    source_db_of(request.duration_us, measured)
}

pub fn source_db_of<'a>(
    duration_us: Us,
    measured: impl Iterator<Item = (&'a Span, &'a [Option<f32>])>,
) -> Vec<f32> {
    let window = window();
    let mut decibels = vec![SILENCE_DB; windows_covering(duration_us, window)];
    for (span, envelope) in measured {
        fill(&mut decibels, span, envelope, window);
    }
    decibels
}

fn fill(decibels: &mut [f32], span: &Span, envelope: &[Option<f32>], window: Window) {
    let Ok(curve) = SpeedCurve::new(span.speed_keys.clone(), span.speed) else {
        return;
    };
    let first = windows_covering(span.start_us, window);
    let last = windows_covering(span.end_us, window).min(decibels.len());
    for (index, slot) in decibels.iter_mut().enumerate().take(last).skip(first) {
        let local_us = index as Us * window.window_us - span.start_us;
        let offset = (span.source_in_us + curve.source_span(local_us)) / window.window_us;
        let level = usize::try_from(offset)
            .ok()
            .and_then(|offset| envelope.get(offset));
        if let Some(level) = level {
            *slot = level_db(*level);
        }
    }
}

fn level_db(level: Option<f32>) -> f32 {
    match level {
        Some(decibels) if decibels.is_finite() => decibels.max(SILENCE_DB),
        _ => SILENCE_DB,
    }
}

fn windows_covering(time_us: Us, window: Window) -> usize {
    let windows = (time_us + window.window_us - 1) / window.window_us;
    usize::try_from(windows.max(0)).unwrap_or(0)
}
