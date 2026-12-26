use super::gamut::{ap0_to_rec709, awg_to_ap0, multiply};
use super::log2::{CURVE, decode_to_ap0};
use super::rec709::{SHOULDER_START, working_to_rec709};
use crate::model::SourceProfile;
use serde::Serialize;

pub fn to_rec709(profile: SourceProfile, texel: [f32; 4]) -> [f32; 4] {
    match profile {
        SourceProfile::AppleLog2 => apple_log2_to_rec709(texel),
        _ => texel,
    }
}

fn apple_log2_to_rec709([red, green, blue, alpha]: [f32; 4]) -> [f32; 4] {
    let code = [red, green, blue].map(f64::from);
    let [r, g, b] = working_to_rec709(decode_to_ap0(code));
    [r as f32, g as f32, b as f32, alpha]
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShaderTransform {
    pub r0: f64,
    pub sigma: f64,
    pub beta: f64,
    pub gamma: f64,
    pub delta: f64,
    pub code_threshold: f64,
    pub shoulder_start: f64,
    pub rows: [[f64; 3]; 3],
}

pub fn shader_transform(profile: SourceProfile) -> Option<ShaderTransform> {
    (profile == SourceProfile::AppleLog2).then(|| ShaderTransform {
        r0: CURVE.r0,
        sigma: CURVE.sigma,
        beta: CURVE.beta,
        gamma: CURVE.gamma,
        delta: CURVE.delta,
        code_threshold: CURVE.code_threshold,
        shoulder_start: SHOULDER_START,
        rows: multiply(ap0_to_rec709(), awg_to_ap0()),
    })
}
