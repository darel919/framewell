use crate::model::Us;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeRange {
    pub start_us: Us,
    pub end_us: Us,
}

impl TimeRange {
    pub fn duration_us(&self) -> Us {
        self.end_us - self.start_us
    }
}
