use super::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct VideoTrack {
    pub index: u32,
    pub mime: String,
    pub width: u32,
    pub height: u32,
    pub rotation: i32,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum MediaKind {
    #[default]
    Video,
    Audio,
    Image,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Media {
    pub id: String,
    pub uri: String,
    pub name: String,
    pub kind: MediaKind,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub video_tracks: Vec<VideoTrack>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected_video_track_index: Option<u32>,
    pub duration_us: Us,
    pub size_bytes: u64,
    pub modified_ms: i64,
    pub edge_hash: String,
    pub width: u32,
    pub height: u32,
    pub frame_rate: Option<Rate>,
    pub has_audio: bool,
    pub proxy_path: Option<String>,
    pub offline: bool,
    pub bin_id: Option<String>,
    pub keywords: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colour: Option<ColourTags>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colour_evidence: Option<Box<SourceColorEvidence>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub still_evidence: Option<Box<StillEvidence>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_override: Option<InputOverride>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accepted_input: Option<InputOverride>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_revision: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub probed_fingerprint: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Bin {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub smart_query: Option<String>,
}
