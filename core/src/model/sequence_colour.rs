use crate::color::transfer_constants::DIFFUSE_WHITE_NITS;
use serde::{Deserialize, Serialize};

pub const DEFAULT_GRAPHICS_WHITE_NITS: u32 = 203;
pub(crate) const GRAPHICS_WHITE_PRESETS_NITS: [u32; 4] =
    [100, DEFAULT_GRAPHICS_WHITE_NITS, 300, 400];
const GRAPHICS_WHITE_POLICY_VERSION: u32 = 2;
const _: () = assert!(DEFAULT_GRAPHICS_WHITE_NITS as f64 == DIFFUSE_WHITE_NITS);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ColourIntent {
    #[default]
    Automatic,
    Rec709,
    Pq,
    Hlg,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SequenceColourPolicy {
    pub version: u32,
    pub intent: ColourIntent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub automatic_master: Option<ColourIntent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin_media_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_media_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graphics_white_nits: Option<u32>,
    pub legacy: bool,
    pub legacy_grade_domain: bool,
}

impl Default for SequenceColourPolicy {
    fn default() -> Self {
        Self {
            version: 1,
            intent: ColourIntent::Automatic,
            automatic_master: None,
            origin_media_id: None,
            pending_media_id: None,
            graphics_white_nits: None,
            legacy: false,
            legacy_grade_domain: false,
        }
    }
}

impl SequenceColourPolicy {
    pub fn master(&self) -> Option<ColourIntent> {
        if self.legacy {
            return None;
        }
        match self.intent {
            ColourIntent::Automatic => self.automatic_master,
            explicit => Some(explicit),
        }
    }

    pub fn graphics_white_nits(&self) -> u32 {
        self.graphics_white_nits
            .unwrap_or(DEFAULT_GRAPHICS_WHITE_NITS)
    }

    pub(crate) fn set_graphics_white(&mut self, nits: u32) -> Result<(), &'static str> {
        if !GRAPHICS_WHITE_PRESETS_NITS.contains(&nits) {
            return Err("unsupported graphics white");
        }
        self.graphics_white_nits = (nits != DEFAULT_GRAPHICS_WHITE_NITS).then_some(nits);
        self.version = if self.graphics_white_nits.is_some() {
            GRAPHICS_WHITE_POLICY_VERSION
        } else {
            Self::default().version
        };
        Ok(())
    }

    pub fn is_supported(&self) -> bool {
        matches!(self.version, 1 | GRAPHICS_WHITE_POLICY_VERSION)
            && self.automatic_master != Some(ColourIntent::Automatic)
            && GRAPHICS_WHITE_PRESETS_NITS.contains(&self.graphics_white_nits())
    }

    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}
