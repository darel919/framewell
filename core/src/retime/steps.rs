use super::clip::{is_keyed, speed_curve};
use crate::model::{Clip, Us};
use serde::Serialize;

const STEP_US: Us = 33_333;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeedStep {
    pub start_us: Us,
    pub end_us: Us,
    pub source_offset_us: Us,
    pub speed: f32,
    pub pitch: f32,
}

pub fn speed_steps(clip: &Clip, start_us: Us, end_us: Us) -> Vec<SpeedStep> {
    if !is_keyed(clip) {
        return Vec::new();
    }
    let curve = speed_curve(clip);
    let local_start = start_us - clip.start_us;
    let local_end = end_us - clip.start_us;
    let base = curve.source_at(local_start);
    let mut steps = Vec::new();
    let mut from = local_start;
    while from < local_end {
        let to = (from + STEP_US).min(local_end);
        let speed = curve.speed_at(from + (to - from) / 2);
        steps.push(SpeedStep {
            start_us: clip.start_us + from,
            end_us: clip.start_us + to,
            source_offset_us: curve.source_at(from) - base,
            speed,
            pitch: if clip.preserve_pitch { 1.0 } else { speed },
        });
        from = to;
    }
    steps
}
