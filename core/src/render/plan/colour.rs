use crate::model::{Clip, LutKind, SourceProfile};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum InputStage {
    None,
    BuiltIn,
    ConversionLut,
}

pub fn input_stage(clip: &Clip) -> InputStage {
    if is_conversion(clip) {
        InputStage::ConversionLut
    } else if clip.source_profile == SourceProfile::AppleLog2 {
        InputStage::BuiltIn
    } else {
        InputStage::None
    }
}

pub fn look_intensity(kind: LutKind, intensity: f32) -> f32 {
    match kind {
        LutKind::Look => intensity.clamp(0.0, 1.0),
        LutKind::Conversion => 0.0,
    }
}

fn is_conversion(clip: &Clip) -> bool {
    clip.lut_path.is_some() && clip.lut_kind == LutKind::Conversion
}
