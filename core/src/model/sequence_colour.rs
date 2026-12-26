use serde::{Deserialize, Serialize};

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

    pub fn is_supported(&self) -> bool {
        self.version == Self::default().version
            && self.automatic_master != Some(ColourIntent::Automatic)
    }

    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}
