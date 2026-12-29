use super::analysis::MIN_FRAMES;
use crate::model::{Clip, Us};
use crate::reference::timeline::source::source_time;
use serde::Serialize;

const FRAME_INTERVAL_US: Us = 200_000;
const MAX_FRAMES: usize = 150;
const ANALYSIS_WIDTH: u32 = 128;
const FALLBACK_ASPECT: (u32, u32) = (16, 9);

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub width: u32,
    pub height: u32,
    pub frames: Vec<PlannedFrame>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedFrame {
    pub time_us: Us,
    pub source_us: Us,
}

pub fn plan(clip: &Clip, media_width: u32, media_height: u32) -> Result<Plan, String> {
    let (width, height) = analysis_size(media_width, media_height);
    let count = sample_count(clip.duration_us);
    if count < MIN_FRAMES {
        return Err(
            "clip is too short for stabilisation: at least two samples are required".into(),
        );
    }
    let frames = (0..count).map(|index| sample(clip, index, count)).collect();
    Ok(Plan {
        width,
        height,
        frames,
    })
}

fn sample_count(duration_us: Us) -> usize {
    usize::try_from(duration_us / FRAME_INTERVAL_US)
        .unwrap_or(0)
        .min(MAX_FRAMES)
}

fn sample(clip: &Clip, index: usize, count: usize) -> PlannedFrame {
    let time_us = clip.duration_us * (2 * index as Us + 1) / (2 * count as Us);
    let source_us = source_time(clip, clip.start_us + time_us);
    PlannedFrame { time_us, source_us }
}

fn analysis_size(media_width: u32, media_height: u32) -> (u32, u32) {
    let (width, height) = if media_width == 0 || media_height == 0 {
        FALLBACK_ASPECT
    } else {
        (media_width, media_height)
    };
    let scaled = u64::from(ANALYSIS_WIDTH) * u64::from(height) / u64::from(width);
    let height = u32::try_from(scaled.max(2)).unwrap_or(ANALYSIS_WIDTH);
    (ANALYSIS_WIDTH, height)
}
