use crate::color::master::Contributor;
use crate::compositor::Domain;
use crate::model::{Clip, GradeDomain, LutKind, SourceProfile};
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

pub fn sdr_rendition_grade(clip: &Clip, contributor: Contributor, domain: Domain) -> bool {
    clip.grade_domain == Some(GradeDomain::Legacy)
        && contributor.is_hdr()
        && matches!(domain, Domain::Mastered(_))
}

fn is_conversion(clip: &Clip) -> bool {
    clip.lut_path.is_some() && clip.lut_kind == LutKind::Conversion
}
