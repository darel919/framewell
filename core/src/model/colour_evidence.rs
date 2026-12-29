use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ColourSignal {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primaries: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matrix: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_range: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ColourObservation {
    pub signal: ColourSignal,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub platform_codes: BTreeMap<String, i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bit_depth: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subsampling: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chroma_siting: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icc: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gain_map: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub static_metadata: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_metadata: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DecoderColourEvidence {
    pub output: ColourObservation,
    pub pixel_format: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transformations: Option<Vec<String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DynamicHdr {
    Hdr10Plus,
    DolbyVision,
    GainMap,
    Unknown,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SourceColorEvidence {
    pub track_index: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_hdr: Option<DynamicHdr>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_id: Option<u32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub container: Vec<ColourObservation>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub codec: Vec<ColourObservation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub android_format: Option<ColourObservation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decoder: Option<DecoderColourEvidence>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct InputOverride {
    pub signal: ColourSignal,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PreMapping {
    pub exposure_stops: f32,
    pub highlight_recovery: f32,
}

impl PreMapping {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    pub fn is_valid(&self) -> bool {
        (-8.0..=8.0).contains(&self.exposure_stops)
            && (0.0..=1.0).contains(&self.highlight_recovery)
    }
}
