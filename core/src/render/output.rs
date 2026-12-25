use crate::model::{Project, Rate, Sequence, Us};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowRequest {
    project: Box<Project>,
    start_us: Us,
    end_us: Option<Us>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Window {
    pub start_us: Us,
    pub end_us: Us,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RateRequest {
    project: Box<Project>,
    export_frame_rate: Option<Rate>,
    output_height: i64,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputRate {
    pub rate: Rate,
    pub nominal: i64,
    pub overlay_scale: f32,
}

pub fn active_sequence(project: &Project) -> Result<&Sequence, String> {
    project
        .sequence(&project.active_sequence_id)
        .ok_or_else(|| "active sequence is missing".to_string())
}

pub fn render_window(request: WindowRequest) -> Result<Window, String> {
    let sequence = active_sequence(&request.project)?;
    let frame_us = frame_duration_us(sequence);
    let total = sequence.duration_us().max(frame_us);
    let start_us = request.start_us.clamp(0, total - frame_us);
    let end_us = request
        .end_us
        .unwrap_or(total)
        .clamp(start_us + frame_us, total);
    Ok(Window { start_us, end_us })
}

pub fn output_rate(request: RateRequest) -> Result<OutputRate, String> {
    let sequence = active_sequence(&request.project)?;
    let rate = match request.export_frame_rate {
        Some(rate) => rate,
        None => whole_rate(sequence)?,
    };
    Ok(OutputRate {
        rate,
        nominal: rate.timebase(),
        overlay_scale: request.output_height as f32 / sequence.height.max(1) as f32,
    })
}

fn whole_rate(sequence: &Sequence) -> Result<Rate, String> {
    let frames = (sequence_fps(sequence).round() as u32).max(1);
    Rate::new(frames, 1).ok_or_else(|| "frame rate must be positive".to_string())
}

pub fn frame_duration_us(sequence: &Sequence) -> Us {
    ((1_000_000.0 / f64::from(sequence_fps(sequence))) as Us).max(1)
}

fn sequence_fps(sequence: &Sequence) -> f32 {
    sequence.fps_num as f32 / sequence.fps_den.max(1) as f32
}
