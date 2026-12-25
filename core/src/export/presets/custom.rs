use super::{BitrateRange, Codec, FrameRate, Kind, Preset};
use crate::export::geometry;
use serde::Serialize;

pub const MIN_SHORT_EDGE: i64 = 128;
pub const MAX_SHORT_EDGE: i64 = 4320;
const FPS: i64 = 30;
const BITS_PER_SHORT_EDGE_PIXEL: f64 = 11_000.0;
const MIN_BITRATE: i64 = 1_000_000;
const MAX_BITRATE: i64 = 40_000_000;

#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum Check {
    Blank,
    Invalid {
        problem: Problem,
    },
    Probe {
        preset: Preset,
        output: geometry::Size,
    },
    Valid {
        preset: Preset,
        output: geometry::Size,
    },
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Problem {
    NotANumber,
    NotEven,
    OutOfRange { min: i64, max: i64 },
    ExceedsSequence { limit: i64 },
    EncoderRefuses { output: geometry::Size },
}

pub fn preset(short_edge: i64) -> Preset {
    Preset {
        id: format!("custom-{}-{short_edge}-{FPS}", Codec::H264.id()),
        kind: Kind::Custom,
        codec: Codec::H264,
        short_edge,
        frame_rate: FrameRate::whole(FPS),
        video_mime: Codec::H264.mime(),
        video_bitrate: bitrate(short_edge),
        video_bitrate_range: BitrateRange {
            min: MIN_BITRATE,
            max: MAX_BITRATE,
        },
        hdr: false,
        exact: true,
        delivery: None,
    }
}

pub fn short_edge_of(preset_id: &str) -> Option<i64> {
    let parts: Vec<&str> = preset_id.split('-').collect();
    let fps = FPS.to_string();
    let matches = parts.len() == 4
        && parts[0] == "custom"
        && parts[1] == Codec::H264.id()
        && parts[3] == fps.as_str();
    if matches {
        parts[2].parse::<i32>().ok().map(i64::from)
    } else {
        None
    }
}

pub fn check(text: &str, source: geometry::Size, encoder_accepts: Option<bool>) -> Check {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Check::Blank;
    }
    let Ok(short_edge) = trimmed.parse::<i32>() else {
        return Check::Invalid {
            problem: Problem::NotANumber,
        };
    };
    let short_edge = i64::from(short_edge);
    if !(MIN_SHORT_EDGE..=MAX_SHORT_EDGE).contains(&short_edge) {
        let problem = Problem::OutOfRange {
            min: MIN_SHORT_EDGE,
            max: MAX_SHORT_EDGE,
        };
        return Check::Invalid { problem };
    }
    if short_edge % 2 != 0 {
        return Check::Invalid {
            problem: Problem::NotEven,
        };
    }
    candidate_check(preset(short_edge), source, encoder_accepts)
}

fn candidate_check(preset: Preset, source: geometry::Size, encoder_accepts: Option<bool>) -> Check {
    let Some(output) = preset.output_for(source) else {
        let limit = source.width.min(source.height);
        return Check::Invalid {
            problem: Problem::ExceedsSequence { limit },
        };
    };
    match encoder_accepts {
        None => Check::Probe { preset, output },
        Some(true) => Check::Valid { preset, output },
        Some(false) => Check::Invalid {
            problem: Problem::EncoderRefuses { output },
        },
    }
}

fn bitrate(short_edge: i64) -> i64 {
    ((short_edge as f64) * BITS_PER_SHORT_EDGE_PIXEL)
        .round()
        .clamp(MIN_BITRATE as f64, MAX_BITRATE as f64) as i64
}
