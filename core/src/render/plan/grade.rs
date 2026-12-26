use super::colour::look_intensity;
use crate::model::{AutoCorrection, ColorGrade, LutKind};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GradeRequest {
    color: Box<ColorGrade>,
    lut_intensity: f32,
    #[serde(default)]
    lut_kind: LutKind,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GradePlan {
    pub auto: Option<AutoCorrection>,
    pub lift: [f32; 3],
    pub gamma: [f32; 3],
    pub gain: [f32; 3],
    pub saturation: f32,
    pub hue_radians: f32,
    pub lightness: f32,
    pub lut_intensity: f32,
}

pub fn grade_plan(request: GradeRequest) -> GradePlan {
    let color = *request.color;
    GradePlan {
        auto: color.auto,
        lift: color.lift,
        gamma: color.gamma,
        gain: color.gain,
        saturation: color.saturation,
        hue_radians: f64::from(color.hue_degrees).to_radians() as f32,
        lightness: color.lightness,
        lut_intensity: look_intensity(request.lut_kind, request.lut_intensity),
    }
}
