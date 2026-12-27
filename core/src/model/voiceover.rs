use super::Us;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct VoiceoverTakes {
    pub anchor_us: Us,
    pub takes: Vec<VoiceoverTake>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct VoiceoverTake {
    pub media_id: String,
    pub start_us: Us,
    pub source_in_us: Us,
    pub duration_us: Us,
}
