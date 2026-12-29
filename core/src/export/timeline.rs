use super::colour::Observations;
use super::delivery::DeliveryTarget;
use super::geometry::Size;
use super::range::ExportRange;
use crate::model::{Rate, SourceColorEvidence};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceFact {
    pub evidence: SourceColorEvidence,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Expectation {
    pub rate: Rate,
    pub duration_us: i64,
    pub frames: i64,
    pub has_audio: bool,
    pub raster: Option<Size>,
    pub target: Option<DeliveryTarget>,
    #[serde(default)]
    pub audio_only: bool,
    pub range: Option<ExportRange>,
    pub route: Option<String>,
    pub segment: Option<usize>,
    #[serde(default)]
    pub segments: Vec<serde_json::Value>,
    #[serde(default)]
    pub render_decision: Option<serde_json::Value>,
    #[serde(default)]
    pub source_facts: Vec<SourceFact>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Facts {
    pub audio_sample_rate: i64,
    pub audio_channels: i64,
    pub raster: Size,
    #[serde(default)]
    pub evidence: Observations,
}

#[derive(Debug)]
pub struct Timeline {
    pub video_us: Vec<i64>,
    pub audio_us: Vec<i64>,
    pub facts: Facts,
}
