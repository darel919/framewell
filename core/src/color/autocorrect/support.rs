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
    InputNotQualified,
}

pub fn analysis_support(signal: Option<ColourSignal>) -> AnalysisSupport {
    match signal {
        Some(signal) if matches!(signal.transfer, Some(PQ_TRANSFER | HLG_TRANSFER)) => {
            AnalysisSupport::Unsupported {
                reason: UnsupportedReason::HdrNotQualified,
            }
        }
        Some(signal)
            if signal.primaries == Some(1)
                && signal.transfer == Some(1)
                && matches!(signal.matrix, None | Some(0 | 1)) =>
        {
            AnalysisSupport::Supported
        }
        _ => AnalysisSupport::Unsupported {
            reason: UnsupportedReason::InputNotQualified,
        },
    }
}
