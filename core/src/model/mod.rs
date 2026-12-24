mod audio;
mod clip;
mod mask;
mod media;
mod rate;
mod sequence;
mod track;

pub use audio::*;
pub use clip::*;
pub use mask::*;
pub use media::*;
pub use rate::*;
pub use sequence::*;
pub use track::*;

use serde::{Deserialize, Serialize};

pub const FORMAT_VERSION: u32 = 2;

pub type Us = i64;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Project {
    pub format_version: u32,
    pub id: String,
    pub name: String,
    pub fps_num: u32,
    pub fps_den: u32,
    pub width: u32,
    pub height: u32,
    pub media: Vec<Media>,
    pub bins: Vec<Bin>,
    pub tracks: Vec<Track>,
    pub markers: Vec<Marker>,
    pub sequence_id: String,
    pub sequence_name: String,
    pub sequences: Vec<Sequence>,
    pub next_id: u64,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            format_version: FORMAT_VERSION,
            id: String::new(),
            name: "Untitled".into(),
            fps_num: 30,
            fps_den: 1,
            width: 1920,
            height: 1080,
            media: Vec::new(),
            bins: Vec::new(),
            tracks: Vec::new(),
            markers: Vec::new(),
            sequence_id: "sequence-main".into(),
            sequence_name: "Sequence 1".into(),
            sequences: Vec::new(),
            next_id: 1,
        }
    }
}

impl Project {
    pub fn alloc_id(&mut self, prefix: &str) -> String {
        let id = format!("{prefix}{}", self.next_id);
        self.next_id += 1;
        id
    }

    pub fn all_tracks(&self) -> impl Iterator<Item = &Track> {
        self.tracks
            .iter()
            .chain(self.sequences.iter().flat_map(|s| &s.tracks))
    }

    pub fn duration_us(&self) -> Us {
        self.tracks
            .iter()
            .flat_map(|t| &t.clips)
            .map(Clip::end_us)
            .max()
            .unwrap_or(0)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Marker {
    pub id: String,
    pub time_us: Us,
    pub name: String,
    pub color_argb: u32,
}
