mod audio;
mod clip;
mod colour;
mod colour_evidence;
mod ease;
mod held;
mod integrity;
mod lut_kind;
mod mask;
mod media;
mod new_visual_clip_size;
mod rate;
mod renderer;
mod sequence;
mod sequence_colour;
mod source_profile;
mod still_evidence;
mod track;
mod voiceover;

pub use audio::*;
pub use clip::*;
pub use colour::*;
pub use colour_evidence::*;
pub use ease::*;
pub use held::*;
pub use integrity::validate;
pub use lut_kind::*;
pub use mask::*;
pub use media::*;
pub use new_visual_clip_size::*;
pub use rate::*;
pub use renderer::*;
pub use sequence::*;
pub use sequence_colour::*;
pub use source_profile::*;
pub use still_evidence::*;
pub use track::*;
pub use voiceover::*;

use serde::{Deserialize, Serialize};

pub const FORMAT_VERSION: u32 = 8;
pub const FIRST_SEQUENCE_ID: &str = "sequence-main";

pub type Us = i64;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Project {
    pub format_version: u32,
    pub id: String,
    pub name: String,
    pub media: Vec<Media>,
    pub bins: Vec<Bin>,
    pub active_sequence_id: String,
    pub sequences: Vec<Sequence>,
    pub next_id: u64,
    #[serde(default, skip_serializing_if = "Renderer::is_auto")]
    pub renderer: Renderer,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub held: Vec<HeldValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_visual_clip_size: Option<NewVisualClipSize>,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            format_version: FORMAT_VERSION,
            id: String::new(),
            name: "Untitled".into(),
            media: Vec::new(),
            bins: Vec::new(),
            active_sequence_id: FIRST_SEQUENCE_ID.into(),
            sequences: vec![Sequence {
                id: FIRST_SEQUENCE_ID.into(),
                name: "Sequence 1".into(),
                ..Sequence::default()
            }],
            next_id: 1,
            renderer: Renderer::Auto,
            held: Vec::new(),
            new_visual_clip_size: None,
        }
    }
}

impl Project {
    pub fn alloc_id(&mut self, prefix: &str) -> String {
        let id = format!("{prefix}{}", self.next_id);
        self.next_id += 1;
        id
    }

    pub fn sequence(&self, sequence_id: &str) -> Option<&Sequence> {
        self.sequences.iter().find(|s| s.id == sequence_id)
    }

    pub fn all_tracks(&self) -> impl Iterator<Item = &Track> {
        self.sequences.iter().flat_map(|s| &s.tracks)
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

pub(crate) fn is_enabled(enabled: &bool) -> bool {
    *enabled
}
