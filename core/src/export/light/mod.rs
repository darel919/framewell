#[cfg(any(target_os = "android", test))]
pub mod meter;
mod verify;

#[cfg(test)]
mod tests;

pub use verify::metadata_issue;

use crate::model::ColourTransfer;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Luminance {
    pub max_cll: f64,
    pub max_fall: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentLight {
    pub max_cll: u16,
    pub max_fall: u16,
}

impl ContentLight {
    pub fn from_clli(payload: &[u8]) -> Option<Self> {
        let [max_cll_high, max_cll_low, max_fall_high, max_fall_low]: [u8; 4] =
            payload.try_into().ok()?;
        Some(Self {
            max_cll: u16::from_be_bytes([max_cll_high, max_cll_low]),
            max_fall: u16::from_be_bytes([max_fall_high, max_fall_low]),
        })
    }

    pub fn describe(self) -> String {
        format!("MaxCLL {} MaxFALL {}", self.max_cll, self.max_fall)
    }
}

pub fn luminance_of(segment: &Value) -> Option<Luminance> {
    let value = segment.get("encoder")?.get("luminance")?;
    serde_json::from_value(value.clone()).ok()
}

pub fn for_transfer(
    transfer: Option<ColourTransfer>,
    parts: impl IntoIterator<Item = Option<Luminance>>,
) -> Option<ContentLight> {
    if transfer != Some(ColourTransfer::Pq) {
        return None;
    }
    combine(parts)
}

fn combine(parts: impl IntoIterator<Item = Option<Luminance>>) -> Option<ContentLight> {
    let mut levels: Option<Luminance> = None;
    for part in parts {
        let part = part?;
        levels = Some(match levels {
            None => part,
            Some(seen) => Luminance {
                max_cll: seen.max_cll.max(part.max_cll),
                max_fall: seen.max_fall.max(part.max_fall),
            },
        });
    }
    let levels = levels?;
    Some(ContentLight {
        max_cll: round_code(levels.max_cll),
        max_fall: round_code(levels.max_fall),
    })
}

fn round_code(nits: f64) -> u16 {
    nits.round().clamp(0.0, f64::from(u16::MAX)) as u16
}
