use crate::color::hdr::Hdr;
use crate::model::{ColourTags, ColourTransfer};
use serde::Deserialize;

pub const CODEC: &str = "video/avc";
pub const SDR_PASS: &str = "sdr-pass/1";
pub const HDR_TO_SDR: &str = "hdr-to-sdr/1";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Query {
    pub fingerprint: String,
    pub source: Option<ColourTags>,
}

pub fn baked_for(source: Option<ColourTags>) -> &'static str {
    if Hdr::of(source).is_some() {
        HDR_TO_SDR
    } else {
        SDR_PASS
    }
}

pub fn known_sdr(source: Option<ColourTags>) -> bool {
    source.is_some_and(|tags| tags.transfer == ColourTransfer::Sdr)
}

pub fn key(fingerprint: &str, source: Option<ColourTags>) -> String {
    format!("{fingerprint}|{}|{CODEC}", baked_for(source))
}
