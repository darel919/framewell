use crate::color::hdr::Hdr;
use crate::model::ColourTags;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum AnalysisSupport {
    Supported,
    Unsupported { reason: UnsupportedReason },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum UnsupportedReason {
    HdrNotQualified,
}

pub fn analysis_support(colour: Option<ColourTags>) -> AnalysisSupport {
    match Hdr::of(colour) {
        Some(_) => AnalysisSupport::Unsupported {
            reason: UnsupportedReason::HdrNotQualified,
        },
        None => AnalysisSupport::Supported,
    }
}
