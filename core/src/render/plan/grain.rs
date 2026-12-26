use crate::model::{FilmGrain, Us};
use serde::Serialize;

const AMPLITUDE: f32 = 0.12;
const REFERENCE_HEIGHT: f32 = 1080.0;
const MIN_SIZE: f32 = 0.01;

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GrainPlan {
    pub strength: f32,
    pub pixels_per_texel: f32,
    pub chroma: f32,
}

pub fn grain_plan(grain: Option<&FilmGrain>, output_height: Us) -> Option<GrainPlan> {
    grain.map(|grain| GrainPlan {
        strength: grain.amount.clamp(0.0, 1.0) * AMPLITUDE,
        pixels_per_texel: grain.size.max(MIN_SIZE) * output_height as f32 / REFERENCE_HEIGHT,
        chroma: grain.chroma.clamp(0.0, 1.0),
    })
}
