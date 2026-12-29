use super::ColourSignal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum StillFormat {
    Jpeg,
    Png,
    Heif,
    #[default]
    Other,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum StillProfile {
    #[default]
    Missing,
    Unscanned,
    Srgb,
    DisplayP3,
    Unsupported,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct StillEvidence {
    pub format: StillFormat,
    pub profile: StillProfile,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signal: Option<ColourSignal>,
    pub orientation: u16,
    pub gain_map: bool,
    pub dynamic_metadata: bool,
    pub hdr_unscanned: bool,
    pub alpha: bool,
    pub inspection_failed: bool,
}

impl StillEvidence {
    pub fn hdr_limitation(&self) -> Option<&'static str> {
        if self.inspection_failed {
            return Some("its colour and HDR metadata could not be inspected");
        }
        if self.gain_map {
            return Some("its HDR gain map is not decoded");
        }
        if self.dynamic_metadata {
            return Some("its dynamic HDR metadata is not decoded");
        }
        if self.hdr_unscanned {
            return Some("its HDR metadata may lie beyond the scanned part of the file");
        }
        if self.signal.is_some_and(|signal| !supported_signal(signal)) {
            return Some("its HEIF colour signal is unsupported or uses an HDR transfer");
        }
        if self.profile == StillProfile::Unsupported {
            return Some("its ICC profile is unsupported");
        }
        if self.profile == StillProfile::Unscanned {
            return Some("its colour profile metadata is incomplete");
        }
        None
    }
}

fn supported_signal(signal: ColourSignal) -> bool {
    matches!(signal.transfer, Some(1 | 13)) && matches!(signal.primaries, Some(1 | 12))
}
