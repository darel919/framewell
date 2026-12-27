use crate::color::hdr::Hdr;
use crate::model::{ColourStandard, ColourTags, ColourTransfer};
use serde::Deserialize;

pub const CODEC: &str = "video/avc";
pub const SDR_PASS: &str = "sdr-pass/1";
pub const HDR_TO_SDR: &str = "hdr-to-sdr/1";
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
            transfer: ColourTransfer::Pq | ColourTransfer::Hlg,
        }) => HDR_TO_SDR,
        _ => UNKNOWN,
    }
}

pub fn known_sdr(source: Option<ColourTags>) -> bool {
    baked_for(source) == SDR_PASS
}

pub fn key(fingerprint: &str, source: Option<ColourTags>) -> String {
    format!("{fingerprint}|{}|{CODEC}", baked_for(source))
}
