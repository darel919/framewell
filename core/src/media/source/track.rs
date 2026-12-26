use crate::model::{ColourStandard, ColourTags, ColourTransfer};
use serde::Deserialize;

const UNKNOWN: &str = "unknown";
const UNTAGGED: &str = "untagged";
const YUV420: &str = "4:2:0";
const YUV422: &str = "4:2:2";
const YUV444: &str = "4:4:4";

const HEVC_MAIN: i32 = 0x01;
const HEVC_MAIN10: i32 = 0x02;
const HEVC_MAIN_STILL: i32 = 0x04;
const HEVC_MAIN10_HDR10: i32 = 0x1000;
const HEVC_MAIN10_HDR10_PLUS: i32 = 0x2000;

const AVC_BASELINE: i32 = 0x01;
const AVC_MAIN: i32 = 0x02;
const AVC_EXTENDED: i32 = 0x04;
const AVC_HIGH: i32 = 0x08;
const AVC_HIGH10: i32 = 0x10;
const AVC_HIGH422: i32 = 0x20;
const AVC_HIGH444: i32 = 0x40;
const AVC_CONSTRAINED_BASELINE: i32 = 0x10000;
const AVC_CONSTRAINED_HIGH: i32 = 0x80000;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackRequest {
    mime: String,
    profile: Option<i32>,
    colour_standard: Option<i32>,
    colour_transfer: Option<i32>,
    colour_range: Option<i32>,
}

struct Layout {
    bit_depth: Option<u8>,
    chroma: &'static str,
}

pub fn describe(request: TrackRequest) -> String {
    let layout = layout(&request.mime, request.profile);
    format!(
        "codec={} profile={} bitDepth={} chroma={} colourStandard={} colourTransfer={} colourRange={}",
        codec_label(&request.mime),
        optional(request.profile),
        optional(layout.bit_depth),
        layout.chroma,
        colour_tag(request.colour_standard, standard_label),
        colour_tag(request.colour_transfer, transfer_label),
        colour_tag(request.colour_range, range_label),
    )
}

pub fn tags(request: &TrackRequest) -> Option<ColourTags> {
    if request.colour_standard.is_none() && request.colour_transfer.is_none() {
        return None;
    }
    Some(ColourTags {
        standard: match request.colour_standard.map(standard_label) {
            Some("BT709") => ColourStandard::Bt709,
            Some("BT2020") => ColourStandard::Bt2020,
            _ => ColourStandard::Other,
        },
        transfer: request
            .colour_transfer
            .map_or(ColourTransfer::Other, transfer),
    })
}

pub fn transfer(code: i32) -> ColourTransfer {
    match code {
        3 => ColourTransfer::Sdr,
        7 => ColourTransfer::Hlg,
        6 => ColourTransfer::Pq,
        _ => ColourTransfer::Other,
    }
}

fn optional<T: ToString>(value: Option<T>) -> String {
    value.map_or_else(|| UNKNOWN.to_owned(), |value| value.to_string())
}

fn colour_tag(code: Option<i32>, label: fn(i32) -> &'static str) -> String {
    code.map_or_else(
        || UNTAGGED.to_owned(),
        |code| format!("{}({code})", label(code)),
    )
}

fn codec_label(mime: &str) -> &str {
    match mime {
        "video/hevc" => "HEVC",
        "video/avc" => "H.264",
        other => other,
    }
}

pub fn bit_depth(mime: &str, profile: Option<i32>) -> Option<u8> {
    layout(mime, profile).bit_depth
}

fn layout(mime: &str, profile: Option<i32>) -> Layout {
    let (bit_depth, chroma) = match (mime, profile) {
        ("video/av01", Some(1)) => (Some(8), YUV420),
        ("video/av01", Some(2 | 0x1000 | 0x2000)) => (Some(10), YUV420),
        ("video/hevc", Some(HEVC_MAIN | HEVC_MAIN_STILL)) => (Some(8), YUV420),
        ("video/hevc", Some(HEVC_MAIN10 | HEVC_MAIN10_HDR10 | HEVC_MAIN10_HDR10_PLUS)) => {
            (Some(10), YUV420)
        }
        ("video/avc", Some(AVC_BASELINE | AVC_MAIN | AVC_EXTENDED | AVC_HIGH)) => (Some(8), YUV420),
        ("video/avc", Some(AVC_CONSTRAINED_BASELINE | AVC_CONSTRAINED_HIGH)) => (Some(8), YUV420),
        ("video/avc", Some(AVC_HIGH10)) => (Some(10), YUV420),
        ("video/avc", Some(AVC_HIGH422)) => (None, YUV422),
        ("video/avc", Some(AVC_HIGH444)) => (None, YUV444),
        _ => (None, UNKNOWN),
    };
    Layout { bit_depth, chroma }
}

fn standard_label(code: i32) -> &'static str {
    match code {
        1 => "BT709",
        6 => "BT2020",
        _ => "OTHER",
    }
}

fn transfer_label(code: i32) -> &'static str {
    match code {
        3 => "SDR",
        7 => "HLG",
        6 => "PQ",
        _ => "OTHER",
    }
}

fn range_label(code: i32) -> &'static str {
    match code {
        1 => "FULL",
        2 => "LIMITED",
        _ => "OTHER",
    }
}
