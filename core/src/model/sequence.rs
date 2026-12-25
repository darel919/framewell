use super::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Sequence {
    pub id: String,
    pub name: String,
    pub fps_num: u32,
    pub fps_den: u32,
    pub width: u32,
    pub height: u32,
    pub tracks: Vec<Track>,
    pub markers: Vec<Marker>,
    pub revision: u64,
}

impl Default for Sequence {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            fps_num: 30,
            fps_den: 1,
            width: 1920,
            height: 1080,
            tracks: Vec::new(),
            markers: Vec::new(),
            revision: 0,
        }
    }
}

impl Sequence {
    pub fn duration_us(&self) -> Us {
        self.tracks
            .iter()
            .flat_map(|t| &t.clips)
            .map(Clip::end_us)
            .max()
            .unwrap_or(0)
    }
}
