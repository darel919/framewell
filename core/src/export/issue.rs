use super::colour::Finding;
use super::geometry::Size;
use super::range::ExportRange;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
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
    Delivery {
        finding: Finding,
        range: Option<ExportRange>,
        route: Option<String>,
    },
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
