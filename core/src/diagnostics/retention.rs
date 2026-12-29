use serde::{Deserialize, Serialize};

const MILLIS_PER_DAY: i64 = 24 * 60 * 60 * 1000;
const RETENTION_DAYS: i64 = 7;
const RETENTION_MILLIS: i64 = RETENTION_DAYS * MILLIS_PER_DAY;
const MAX_LOG_BYTES: i64 = 20 * 1024 * 1024;
const SEGMENT_BYTES: i64 = MAX_LOG_BYTES / 2;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Policy {
    retention_days: i64,
    max_log_bytes: i64,
}

pub fn policy() -> Policy {
    Policy {
        retention_days: RETENTION_DAYS,
        max_log_bytes: MAX_LOG_BYTES,
    }
}

pub fn cutoff_for(now_ms: i64) -> i64 {
    now_ms - RETENTION_MILLIS
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SegmentAge {
    modified_ms: i64,
    cutoff_ms: i64,
}

impl SegmentAge {
    pub fn expired(&self) -> bool {
        self.modified_ms < self.cutoff_ms
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SegmentWrite {
    active_bytes: i64,
    incoming_bytes: i64,
}

impl SegmentWrite {
    pub fn rotates(&self) -> bool {
        self.active_bytes + self.incoming_bytes > SEGMENT_BYTES
    }
}
