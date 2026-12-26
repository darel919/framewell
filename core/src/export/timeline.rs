use super::colour::ColourTags;
use super::geometry::Size;
use crate::model::Rate;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Expectation {
    pub rate: Rate,
    pub duration_us: i64,
    pub frames: i64,
    pub has_audio: bool,
    pub raster: Option<Size>,
    pub hdr: bool,
    pub mime: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Facts {
    pub audio_sample_rate: i64,
    pub audio_channels: i64,
    pub raster: Size,
    pub colour: ColourTags,
    pub mime: Option<String>,
    pub bit_depth: Option<u8>,
}

#[derive(Debug, Clone)]
pub struct Timeline {
    pub video_us: Vec<i64>,
    pub audio_us: Vec<i64>,
    pub facts: Facts,
}
