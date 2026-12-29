use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColourStandard {
    #[serde(rename = "BT709")]
    Bt709,
    #[serde(rename = "BT2020")]
    Bt2020,
    #[serde(rename = "OTHER")]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColourTransfer {
    #[serde(rename = "SDR")]
    Sdr,
    #[serde(rename = "HLG")]
    Hlg,
    #[serde(rename = "PQ")]
    Pq,
    #[serde(rename = "OTHER")]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColourTags {
    pub standard: ColourStandard,
    pub transfer: ColourTransfer,
}
