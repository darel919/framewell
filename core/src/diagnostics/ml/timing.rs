use serde::{Deserialize, Serialize};

const WINDOW_MS: i64 = 60_000;
const PERCENT: f32 = 100.0;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Run {
    start_ms: i64,
    end_ms: i64,
}

impl Run {
    fn overlap_ms(self, from_ms: i64, to_ms: i64) -> i64 {
        (self.end_ms.min(to_ms) - self.start_ms.max(from_ms)).max(0)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Record {
    runs: Vec<Run>,
    start_ms: i64,
    end_ms: i64,
}

impl Record {
    pub fn apply(mut self) -> Vec<Run> {
        if self.end_ms <= self.start_ms {
            return self.runs;
        }
        let window_end_ms = self.end_ms;
        self.runs.push(Run {
            start_ms: self.start_ms,
            end_ms: window_end_ms,
        });
        self.runs
            .retain(|run| run.end_ms > window_end_ms - WINDOW_MS);
        self.runs
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Busy {
    runs: Vec<Run>,
    started_at_ms: i64,
    now_ms: i64,
}

impl Busy {
    pub fn percent(&self) -> Option<f32> {
        let window_start_ms = self.started_at_ms.max(self.now_ms - WINDOW_MS);
        let span_ms = self.now_ms - window_start_ms;
        if span_ms <= 0 {
            return None;
        }
        let busy_ms: i64 = self
            .runs
            .iter()
            .map(|run| run.overlap_ms(window_start_ms, self.now_ms))
            .sum();
        Some((busy_ms as f32 / span_ms as f32 * PERCENT).clamp(0.0, PERCENT))
    }
}
