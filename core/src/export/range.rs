use super::timing::{index_at_or_after, time_us};
use crate::model::Rate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportRange {
    pub start_us: i64,
    pub end_us: i64,
}

impl ExportRange {
    pub fn duration_us(self) -> i64 {
        self.end_us - self.start_us
    }

    pub fn snapped_to(self, rate: Rate, sequence_duration_us: i64) -> Self {
        let start_index = index_at_or_after(rate, self.start_us);
        let end_index = index_at_or_after(rate, self.end_us);
        Self {
            start_us: time_us(rate, start_index),
            end_us: time_us(rate, end_index).min(sequence_duration_us),
        }
    }
}
