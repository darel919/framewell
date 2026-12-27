use crate::color::transfer_constants::DIFFUSE_WHITE_NITS;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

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
    #[serde(deserialize_with = "intent_field")]
    pub intent: ColourIntent,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "master_field"
    )]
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
        self.unsupported_reason().is_none()
    }

    pub fn unsupported_reason(&self) -> Option<String> {
        if !matches!(self.version, 1 | GRAPHICS_WHITE_POLICY_VERSION) {
            return Some(format!(
                "colourPolicy.version {} is not supported",
                self.version
            ));
        }
        if self.automatic_master == Some(ColourIntent::Automatic) {
            return Some("colourPolicy.automaticMaster cannot be automatic".into());
        }
        let nits = self.graphics_white_nits();
        (!GRAPHICS_WHITE_PRESETS_NITS.contains(&nits))
            .then(|| format!("colourPolicy.graphicsWhiteNits {nits} is not a supported preset"))
    }

    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

fn intent_field<'de, D: Deserializer<'de>>(deserializer: D) -> Result<ColourIntent, D::Error> {
    let value = Value::deserialize(deserializer)?;
    named_intent("intent", &value)
}

fn master_field<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<ColourIntent>, D::Error> {
    Option::<Value>::deserialize(deserializer)?
        .map(|value| named_intent("automaticMaster", &value))
        .transpose()
}

fn named_intent<E: serde::de::Error>(field: &str, value: &Value) -> Result<ColourIntent, E> {
    ColourIntent::deserialize(value)
        .map_err(|_| E::custom(format!("colourPolicy.{field} has unknown value {value}")))
}
