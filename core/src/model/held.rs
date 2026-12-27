use super::*;
use serde::{Deserialize, Serialize};

pub const SOURCE_PROFILE: &str = "sourceProfile";
pub const LUT_KIND: &str = "lutKind";
pub const LUT_COLOUR_SPACE: &str = "lutColourSpace";
pub const DYNAMIC_HDR: &str = "dynamicHdr";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeldValue {
    pub owner: String,
    pub field: String,
    pub raw: String,
}

impl Project {
    pub fn is_held(&self, entry: &HeldValue) -> bool {
        match entry.field.as_str() {
            SOURCE_PROFILE => self
                .clip(&entry.owner)
                .is_some_and(|clip| clip.source_profile.is_auto()),
            LUT_KIND => self
                .clip(&entry.owner)
                .is_some_and(|clip| clip.lut_kind.is_look()),
            LUT_COLOUR_SPACE => self
                .clip(&entry.owner)
                .is_some_and(|clip| clip.lut_colour_space.is_rec709()),
            DYNAMIC_HDR => self.media.iter().any(|media| {
                media.id == entry.owner
                    && media
                        .colour_evidence
                        .as_deref()
                        .is_none_or(|evidence| evidence.dynamic_hdr.is_none())
            }),
            _ => false,
        }
    }

    pub fn prune_held(&mut self) {
        self.held = self
            .held
            .iter()
            .filter(|entry| self.is_held(entry))
            .cloned()
            .collect();
    }

    pub fn release_held(&mut self, owner: &str, field: &str) {
        self.held
            .retain(|entry| !(entry.owner == owner && entry.field == field));
    }

    pub fn held_on(&self, clip: &Clip) -> Option<&HeldValue> {
        self.held.iter().find(|entry| {
            entry.owner == clip.id || clip.media_id.as_deref() == Some(entry.owner.as_str())
        })
    }

    fn clip(&self, id: &str) -> Option<&Clip> {
        self.all_tracks()
            .flat_map(|track| &track.clips)
            .find(|clip| clip.id == id)
    }
}
