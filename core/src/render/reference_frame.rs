use super::fault::Intent;
use crate::model::Us;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameIdentity {
    pub id: String,
    pub sequence_id: String,
    pub sequence_revision: u64,
    pub time_us: Us,
    pub target: String,
    pub display_adaptation: String,
    pub zoom: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SplitComparison {
    pub reference: FrameIdentity,
    pub current: FrameIdentity,
    pub divider: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Diagnostic {
    FalseColor,
    Zebras,
    GamutWarnings,
    Clipping,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompareRequest {
    pub reference: FrameIdentity,
    pub current: FrameIdentity,
    pub divider: f32,
    pub intent: Intent,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticRequest {
    pub intent: Intent,
    #[serde(default)]
    pub diagnostics: Vec<Diagnostic>,
}

pub fn compare(request: CompareRequest) -> Result<SplitComparison, String> {
    if request.intent == Intent::Export {
        return Err("frame comparison is unavailable in export".to_owned());
    }
    if request.reference.target != request.current.target {
        return Err("reference and current frame use different render targets".to_owned());
    }
    if request.reference.display_adaptation != request.current.display_adaptation {
        return Err("reference and current frame use different display adaptations".to_owned());
    }
    if request.reference.zoom != request.current.zoom {
        return Err("reference and current frame use different zoom".to_owned());
    }
    if !request.divider.is_finite() || !(0.0..1.0).contains(&request.divider) {
        return Err("comparison divider must be between zero and one".to_owned());
    }
    Ok(SplitComparison {
        reference: request.reference,
        current: request.current,
        divider: request.divider,
    })
}

pub fn diagnostics(request: DiagnosticRequest) -> Vec<Diagnostic> {
    if request.intent == Intent::Export {
        Vec::new()
    } else {
        request.diagnostics
    }
}
