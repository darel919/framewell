use super::clip::{is_keyed, speed_curve};
use crate::model::{Clip, Us};
use serde::Serialize;

const STEP_US: Us = 33_333;
const MIN_STEP_US: Us = 10;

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
    let end_source = curve.source_at(local_end);
    let mut steps = Vec::new();
    let mut from = local_start;
    let mut source = base;
    for boundary in boundaries(clip, local_start, local_end) {
        while from < boundary {
            let to = if boundary - from < STEP_US + MIN_STEP_US {
                boundary
            } else {
                from + STEP_US
            };
            let next = curve.source_at(to);
            if next <= source || (to < local_end && (to - from < MIN_STEP_US || next >= end_source))
            {
                break;
            }
            let speed = (next - source) as f32 / (to - from) as f32;
            steps.push(SpeedStep {
                start_us: clip.start_us + from,
                end_us: clip.start_us + to,
                source_offset_us: source - base,
                speed,
                pitch: if clip.preserve_pitch { 1.0 } else { speed },
            });
            from = to;
            source = next;
        }
    }
    steps
}

fn boundaries(clip: &Clip, start: Us, end: Us) -> impl Iterator<Item = Us> {
    clip.speed_keys
        .iter()
        .map(|key| key.time_us)
        .filter(move |&at| at > start && at <= end - MIN_STEP_US)
        .chain(std::iter::once(end))
}
