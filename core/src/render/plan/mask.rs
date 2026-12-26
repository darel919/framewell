use crate::model::{GradeMask, MaskShape};
use serde::Serialize;

const MIN_FEATHER: f32 = 0.0001;

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MaskPlan {
    pub center: [f32; 2],
    pub size: [f32; 2],
    pub rotation: f32,
    pub feather: f32,
    pub ellipse: bool,
    pub invert: bool,
}

pub fn mask_plan(mask: &GradeMask) -> MaskPlan {
    MaskPlan {
        center: [mask.center_x, texture_center_y(mask)],
        size: [mask.width, mask.height],
        rotation: rotation_radians(mask),
        feather: mask.feather,
        ellipse: mask.shape == MaskShape::Ellipse,
        invert: mask.invert,
    }
}

pub fn coverage(mask: &GradeMask, u: f32, v: f32, aspect: f32) -> f32 {
    let offset_x = (u - mask.center_x) * aspect;
    let offset_y = v - texture_center_y(mask);
    let (sin, cos) = rotation_radians(mask).sin_cos();
    let local_x = cos * offset_x + sin * offset_y;
    let local_y = -sin * offset_x + cos * offset_y;
    let scaled_x = local_x.abs() / (mask.width * 0.5 * aspect);
    let scaled_y = local_y.abs() / (mask.height * 0.5);
    let shape = match mask.shape {
        MaskShape::Ellipse => (scaled_x * scaled_x + scaled_y * scaled_y).sqrt(),
        MaskShape::Rectangle => scaled_x.max(scaled_y),
    };
    let band = mask.feather.max(MIN_FEATHER) * 0.5;
    let inside = 1.0 - smoothstep(1.0 - band, 1.0 + band, shape);
    if mask.invert { 1.0 - inside } else { inside }
}

fn texture_center_y(mask: &GradeMask) -> f32 {
    1.0 - mask.center_y
}

fn rotation_radians(mask: &GradeMask) -> f32 {
    f64::from(mask.rotation).to_radians() as f32
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
