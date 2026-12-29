use crate::model::{ColourStandard, ColourTags, ColourTransfer};
use serde::Deserialize;

pub const CODEC: &str = "video/avc";
pub const SDR_PASS: &str = "sdr-pass/1";
pub const PQ_TO_SDR: &str = "pq-to-sdr/1";
pub const HLG_TO_SDR: &str = "hlg-to-sdr/1";
pub const UNKNOWN: &str = "unknown";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Query {
    pub fingerprint: String,
    pub source: Option<ColourTags>,
}

pub fn baked_for(source: Option<ColourTags>) -> &'static str {
    match source {
        Some(ColourTags {
            standard: ColourStandard::Bt709,
            transfer: ColourTransfer::Sdr,
        }) => SDR_PASS,
        Some(ColourTags {
            standard: ColourStandard::Bt2020,
            transfer: ColourTransfer::Pq,
        }) => PQ_TO_SDR,
        Some(ColourTags {
            standard: ColourStandard::Bt2020,
            transfer: ColourTransfer::Hlg,
        }) => HLG_TO_SDR,
        _ => UNKNOWN,
    }
}

pub fn key(fingerprint: &str, source: Option<ColourTags>) -> String {
    format!("{fingerprint}|{}|{CODEC}", baked_for(source))
}
