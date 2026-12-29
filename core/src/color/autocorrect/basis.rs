use super::support::{AnalysisSupport, analysis_support};
use crate::model::ColourSignal;
use serde::Deserialize;

const OWN_OUTPUT: &str = "Auto Color analyses the source frame, never a graded or program output.";
const HDR_NOT_QUALIFIED: &str = "HDR sources are not qualified for Auto Color analysis.";
const INPUT_NOT_QUALIFIED: &str =
    "Auto Color requires a resolved Rec.709 SDR source with a supported matrix.";

#[derive(Debug, Deserialize)]
#[serde(tag = "origin", rename_all = "camelCase")]
pub enum Basis {
    Source { signal: Option<ColourSignal> },
    Graded,
    Program,
}

pub fn check(basis: Basis) -> Result<(), String> {
    match basis {
        Basis::Source { signal } => match analysis_support(signal) {
            AnalysisSupport::Supported => Ok(()),
            AnalysisSupport::Unsupported {
                reason: super::support::UnsupportedReason::HdrNotQualified,
            } => Err(HDR_NOT_QUALIFIED.to_owned()),
            AnalysisSupport::Unsupported { .. } => Err(INPUT_NOT_QUALIFIED.to_owned()),
        },
        Basis::Graded | Basis::Program => Err(OWN_OUTPUT.to_owned()),
    }
}
