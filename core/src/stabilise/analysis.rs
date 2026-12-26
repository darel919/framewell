use super::frames::{FrameInput, Luma, decode};
use super::motion::displacement;
use super::path::{accumulate, smooth};
use serde::{Deserialize, Serialize};

pub(super) const MIN_FRAMES: usize = 2;
const SMOOTHING_HALF_WINDOW_US: i64 = 750_000;
const MAX_ZOOM: f32 = 1.2;
const MIN_VISIBLE_SHARE: f32 = 0.1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Analysis {
    pub input_aspect: f32,
    pub zoom: f32,
    pub mean_motion_before: f32,
    pub mean_motion_after: f32,
    pub corrections: Vec<Correction>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Correction {
    pub time_us: i64,
    pub x: f32,
    pub y: f32,
}

pub fn analyse(frames: &[FrameInput]) -> Result<Analysis, String> {
    if frames.len() < MIN_FRAMES {
        return Err("stabilisation needs at least two frames".into());
    }
    let (times, lumas) = decode_all(frames)?;
    let steps: Vec<(i32, i32)> = lumas
        .windows(2)
        .map(|pair| displacement(&pair[0], &pair[1]))
        .collect();
    let path = accumulate(&steps);
    let smoothed = smooth(&times, &path, SMOOTHING_HALF_WINDOW_US);
    let width = lumas[0].width as f32;
    let height = lumas[0].height as f32;
    let corrections = correction_samples(&times, &path, &smoothed, width, height);
    let raw_steps: Vec<[f32; 2]> = steps
        .iter()
        .map(|&(dx, dy)| [dx as f32, dy as f32])
        .collect();
    let residual: Vec<[f32; 2]> = smoothed
        .windows(2)
        .map(|pair| [pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]])
        .collect();
    Ok(Analysis {
        input_aspect: width / height,
        zoom: zoom_for(&corrections),
        mean_motion_before: mean_magnitude(&raw_steps) / width,
        mean_motion_after: mean_magnitude(&residual) / width,
        corrections,
    })
}

fn decode_all(frames: &[FrameInput]) -> Result<(Vec<i64>, Vec<Luma>), String> {
    if frames
        .windows(2)
        .any(|pair| pair[1].time_us <= pair[0].time_us)
    {
        return Err("stabilisation frames must be in time order".into());
    }
    let lumas = frames.iter().map(decode).collect::<Result<Vec<_>, _>>()?;
    let (width, height) = (lumas[0].width, lumas[0].height);
    let uniform = lumas
        .iter()
        .all(|luma| (luma.width, luma.height) == (width, height));
    if width == 0 || height == 0 || !uniform {
        return Err("stabilisation frames must share one non-empty size".into());
    }
    Ok((frames.iter().map(|frame| frame.time_us).collect(), lumas))
}

fn correction_samples(
    times: &[i64],
    path: &[[f32; 2]],
    smoothed: &[[f32; 2]],
    width: f32,
    height: f32,
) -> Vec<Correction> {
    times
        .iter()
        .zip(path.iter().zip(smoothed))
        .map(|(&time_us, (raw, steady))| {
            let dx = steady[0] - raw[0];
            let dy = steady[1] - raw[1];
            Correction {
                time_us,
                x: dx / width,
                y: -dy / height,
            }
        })
        .collect()
}

fn zoom_for(corrections: &[Correction]) -> f32 {
    let worst = corrections
        .iter()
        .map(|sample| sample.x.abs().max(sample.y.abs()))
        .fold(0.0_f32, f32::max);
    (1.0 / (1.0 - 2.0 * worst).max(MIN_VISIBLE_SHARE)).min(MAX_ZOOM)
}

fn mean_magnitude(vectors: &[[f32; 2]]) -> f32 {
    if vectors.is_empty() {
        return 0.0;
    }
    let total: f32 = vectors
        .iter()
        .map(|vector| vector[0].hypot(vector[1]))
        .sum();
    total / vectors.len() as f32
}
