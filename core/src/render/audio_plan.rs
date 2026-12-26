use crate::model::{Clip, Us};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapingRequest {
    clip: Box<Clip>,
    track_gain_db: f32,
    track_pan: f32,
    segment_start_us: Us,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapingPlan {
    pub gain: f32,
    pub left_gain: f32,
    pub right_gain: f32,
    pub fade_in_us: Us,
    pub fade_out_us: Us,
    pub clip_offset_us: Us,
    pub clip_duration_us: Us,
}

pub fn shaping_plan(request: ShapingRequest) -> ShapingPlan {
    gains(
        &request.clip,
        request.track_gain_db,
        request.track_pan,
        request.segment_start_us,
    )
}

pub fn gains(clip: &Clip, gain_db: f32, pan: f32, start: Us) -> ShapingPlan {
    let pan = (clip.pan + pan).clamp(-1.0, 1.0);
    ShapingPlan {
        gain: decibels_to_linear(clip.gain_db + gain_db),
        left_gain: (1.0 - pan).min(1.0),
        right_gain: (1.0 + pan).min(1.0),
        fade_in_us: clip.fade_in_us,
        fade_out_us: clip.fade_out_us,
        clip_offset_us: start - clip.start_us,
        clip_duration_us: clip.duration_us,
    }
}

fn decibels_to_linear(decibels: f32) -> f32 {
    10f64.powf(f64::from(decibels) / 20.0) as f32
}
