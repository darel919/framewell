use serde::{Deserialize, Serialize};

mod shaders;

pub use shaders::motion_shaders;

const PYRAMID_DIVISORS: [u32; 4] = [16, 8, 4, 4];
const SEARCH_STEPS: [f32; 4] = [16.0, 6.0, 3.0, 1.0];
const FLOW_BLOCK: u32 = 2;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanRequest {
    width: u32,
    height: u32,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Level {
    pub divisor: u32,
    pub step: f32,
    pub luma_stride: f32,
    pub luma_width: u32,
    pub luma_height: u32,
    pub cells_width: u32,
    pub cells_height: u32,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MotionPlan {
    pub levels: Vec<Level>,
}

pub fn motion_plan(request: PlanRequest) -> MotionPlan {
    MotionPlan {
        levels: levels(request.width, request.height),
    }
}

pub fn levels(width: u32, height: u32) -> Vec<Level> {
    PYRAMID_DIVISORS
        .iter()
        .zip(SEARCH_STEPS)
        .map(|(&divisor, step)| level(width, height, divisor, step))
        .collect()
}

fn level(width: u32, height: u32, divisor: u32, step: f32) -> Level {
    Level {
        divisor,
        step,
        luma_stride: divisor as f32 / 4.0,
        luma_width: (width / divisor).max(1),
        luma_height: (height / divisor).max(1),
        cells_width: cells(width, divisor),
        cells_height: cells(height, divisor),
    }
}

fn cells(size: u32, divisor: u32) -> u32 {
    (size / (divisor * FLOW_BLOCK)).max(1)
}
