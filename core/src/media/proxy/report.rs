use super::signal::Signal;
use crate::media::source::track::bit_depth;
use crate::model::Rate;
use serde::Deserialize;

const MICROS_PER_SECOND: u64 = 1_000_000;
const DEFAULT_FRAME_US: u64 = 33_333;
const MIN_TOLERANCE_US: u64 = 250_000;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileReport {
    pub duration_us: i64,
    pub width: i32,
    pub height: i32,
    pub has_audio: bool,
    pub audio_mime: Option<String>,
    pub frame_rate: Option<Rate>,
    pub video: Option<VideoReport>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoReport {
    pub mime: String,
    pub profile: Option<i32>,
    pub colour_standard: Option<i32>,
    pub colour_transfer: Option<i32>,
    pub colour_range: Option<i32>,
    #[serde(default)]
    pub colour_matrix: Option<i32>,
    #[serde(default)]
    pub colour_conflict: bool,
    #[serde(default)]
    pub bitstream_complete: bool,
    #[serde(default)]
    pub rotation: Option<i32>,
    #[serde(default)]
    pub first_us: Option<i64>,
}

impl FileReport {
    pub fn video(&self) -> Option<&VideoReport> {
        self.video.as_ref()
    }

    pub fn signal(&self) -> Option<Signal> {
        self.video().map(VideoReport::signal)
    }

    pub fn duration_matches(&self, expected_us: i64) -> bool {
        self.duration_us.abs_diff(expected_us) <= tolerance_us(self.frame_rate)
    }

    pub fn frame_duration_us(&self) -> u64 {
        self.frame_rate.map_or(DEFAULT_FRAME_US, frame_us)
    }
}

impl VideoReport {
    pub fn signal(&self) -> Signal {
        Signal {
            standard: self.colour_standard,
            transfer: self.colour_transfer,
            range: self.colour_range,
            matrix: self.colour_matrix,
        }
    }

    pub fn bit_depth(&self) -> Option<u8> {
        bit_depth(&self.mime, self.profile)
    }
}

fn tolerance_us(rate: Option<Rate>) -> u64 {
    let frame = rate.map_or(DEFAULT_FRAME_US, frame_us);
    (2 * frame).max(MIN_TOLERANCE_US)
}

fn frame_us(rate: Rate) -> u64 {
    let (num, den) = rate.parts();
    match u64::try_from(num) {
        Ok(num) if num > 0 => u64::try_from(den).unwrap_or(0) * MICROS_PER_SECOND / num,
        _ => DEFAULT_FRAME_US,
    }
}
