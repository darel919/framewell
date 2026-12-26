use serde::Serialize;

pub const SEGMENT_US: i64 = 10_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Segment {
    pub index: usize,
    pub start_us: i64,
    pub end_us: i64,
}

pub fn plan(duration_us: i64) -> Result<Vec<Segment>, String> {
    let count = (duration_us + SEGMENT_US - 1) / SEGMENT_US;
    let count = usize::try_from(count).map_err(|_| negative_count(count))?;
    let segments = (0..count).map(|index| segment(index, duration_us));
    Ok(segments.collect())
}

fn negative_count(count: i64) -> String {
    format!("Proxy segment count {count} is negative")
}

fn segment(index: usize, duration_us: i64) -> Segment {
    let start_us = index as i64 * SEGMENT_US;
    Segment {
        index,
        start_us,
        end_us: duration_us.min(start_us + SEGMENT_US),
    }
}
