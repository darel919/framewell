use crate::media::source::track::transfer;
use crate::model::ColourTransfer;
use serde::{Deserialize, Serialize};

const STANDARD_BT709: i32 = 1;
const STANDARD_BT2020: i32 = 6;
const MATRIX_BT709: i32 = 1;
const RANGE_LIMITED: i32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Signal {
    pub standard: Option<i32>,
    pub transfer: Option<i32>,
    pub range: Option<i32>,
    #[serde(default)]
    pub matrix: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Sdr,
    Hdr,
    Untagged,
    Unknown,
}

pub fn classify(signal: Signal) -> Class {
    let Some(code) = signal.transfer else {
        return Class::Untagged;
    };
    match transfer(code) {
        ColourTransfer::Sdr if is_sdr_layout(signal) => Class::Sdr,
        ColourTransfer::Pq | ColourTransfer::Hlg if is_hdr_standard(signal.standard) => Class::Hdr,
        _ => Class::Unknown,
    }
}

fn is_sdr_layout(signal: Signal) -> bool {
    signal.standard == Some(STANDARD_BT709)
        && signal.matrix == Some(MATRIX_BT709)
        && signal.range == Some(RANGE_LIMITED)
}

fn is_hdr_standard(standard: Option<i32>) -> bool {
    standard.is_none_or(|code| code == STANDARD_BT2020)
}
