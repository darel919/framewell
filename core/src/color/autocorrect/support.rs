use crate::model::ColourSignal;
use serde::Serialize;

const PQ_TRANSFER: u16 = 16;
const HLG_TRANSFER: u16 = 18;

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

pub fn analysis_support(signal: Option<ColourSignal>) -> AnalysisSupport {
    match signal.and_then(|signal| signal.transfer) {
        Some(PQ_TRANSFER | HLG_TRANSFER) => AnalysisSupport::Unsupported {
            reason: UnsupportedReason::HdrNotQualified,
        },
        _ => AnalysisSupport::Supported,
    }
}
