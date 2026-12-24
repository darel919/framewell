use super::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum TrackKind {
    #[default]
    Video,
    Audio,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum TrackRole {
    #[default]
    None,
    Narration,
    Dialogue,
    Music,
    Effects,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Track {
    pub id: String,
    pub name: String,
    pub kind: TrackKind,
    pub role: TrackRole,
    pub locked: bool,
    pub solo: bool,
    pub mute: bool,
    pub gain_db: f32,
    pub pan: f32,
    pub height: u32,
    pub ducking: Option<Ducking>,
    pub effects: Vec<AudioEffect>,
    pub clips: Vec<Clip>,
}

impl Default for Track {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            kind: TrackKind::Video,
            role: TrackRole::None,
            locked: false,
            solo: false,
            mute: false,
            gain_db: 0.0,
            pan: 0.0,
            height: 64,
            ducking: None,
            effects: Vec::new(),
            clips: Vec::new(),
        }
    }
}
