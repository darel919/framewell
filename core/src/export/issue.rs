use super::colour::ColourIssue;
use super::geometry::Size;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Issue {
    FrameCount {
        found: i64,
        expected: i64,
    },
    RepeatedFrame {
        at_us: i64,
    },
    OffGridFrame {
        at_us: i64,
        offset_us: i64,
        frame_us: i64,
    },
    Duration {
        actual_us: i64,
        planned_us: i64,
    },
    Raster {
        found: Size,
        expected: Size,
    },
    Colour {
        issue: ColourIssue,
    },
    Encoding {
        expected: u8,
        found: Option<u8>,
    },
    Codec,
    AudioMissing,
    AudioChannels {
        found: i64,
        expected: i64,
    },
    AudioStart {
        offset_us: i64,
        limit_us: i64,
    },
    AudioEnd {
        offset_us: i64,
        limit_us: i64,
    },
    AudioGap {
        at_us: i64,
        gap_us: i64,
    },
    AudioOrder {
        at_us: i64,
    },
}
