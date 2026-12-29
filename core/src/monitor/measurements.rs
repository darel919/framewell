use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

const TRIALS: usize = 30;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sample {
    pub ready_us: Option<u64>,
    pub local_us: Option<u64>,
    pub external_us: Option<u64>,
    pub render_us: Option<u64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrialSummary {
    pub median_us: u64,
    pub p95_us: u64,
    pub worst_us: u64,
}

#[derive(Default)]
pub(super) struct Measurements {
    first: Option<u64>,
    skew: Option<u64>,
    trials: VecDeque<u64>,
    render: VecDeque<u64>,
    anchor: Option<i64>,
    drift: Option<i64>,
    drift_worst: Option<u64>,
}

impl Measurements {
    pub fn record(&mut self, sample: Sample, first: bool) {
        self.skew = sample
            .external_us
            .zip(sample.local_us)
            .map(|(tv, local)| tv.abs_diff(local));
        if let Some(render) = sample.render_us {
            if self.render.len() == TRIALS {
                self.render.pop_front();
            }
            self.render.push_back(render);
        }
        if first {
            self.first = sample
                .external_us
                .zip(sample.ready_us)
                .and_then(|(tv, ready)| tv.checked_sub(ready));
            if let Some(first) = self.first {
                if self.trials.len() == TRIALS {
                    self.trials.pop_front();
                }
                self.trials.push_back(first);
            }
        }
    }

    pub fn invalidate_frame(&mut self) {
        self.first = None;
        self.skew = None;
        self.render.clear();
        self.anchor = None;
        self.drift = None;
    }

    pub fn record_playhead(&mut self, pts_us: i64, clock_us: i64) {
        let offset = clock_us.saturating_sub(pts_us);
        let anchor = *self.anchor.get_or_insert(offset);
        let drift = offset.saturating_sub(anchor);
        self.drift = Some(drift);
        self.drift_worst = Some(self.drift_worst.unwrap_or(0).max(drift.unsigned_abs()));
    }

    pub fn drift(&self) -> Option<i64> {
        self.drift
    }

    pub fn drift_worst(&self) -> Option<u64> {
        self.drift_worst
    }

    pub fn first(&self) -> Option<u64> {
        self.first
    }

    pub fn skew(&self) -> Option<u64> {
        self.skew
    }

    pub fn render_p95(&self) -> Option<u64> {
        Self::sorted(&self.render)?
            .get((TRIALS * 95).div_ceil(100) - 1)
            .copied()
    }

    fn sorted(samples: &VecDeque<u64>) -> Option<Vec<u64>> {
        if samples.len() != TRIALS {
            return None;
        }
        let mut sorted: Vec<_> = samples.iter().copied().collect();
        sorted.sort_unstable();
        Some(sorted)
    }

    pub fn summary(&self) -> Option<TrialSummary> {
        let sorted = Self::sorted(&self.trials)?;
        let lower = *sorted.get(TRIALS / 2 - 1)?;
        let upper = *sorted.get(TRIALS / 2)?;
        Some(TrialSummary {
            median_us: lower + (upper - lower) / 2,
            p95_us: *sorted.get((TRIALS * 95).div_ceil(100) - 1)?,
            worst_us: *sorted.last()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_only_recorded_clock_samples_and_requires_thirty_trials() {
        let mut metrics = Measurements::default();
        for delay in 1..=30 {
            assert!(metrics.summary().is_none());
            metrics.record(
                Sample {
                    ready_us: Some(100),
                    local_us: Some(90),
                    external_us: Some(100 + delay),
                    render_us: Some(delay),
                },
                true,
            );
        }
        assert_eq!(metrics.first(), Some(30));
        assert_eq!(metrics.render_p95(), Some(29));
        assert_eq!(metrics.skew(), Some(40));
        assert_eq!(
            metrics
                .summary()
                .map(|value| (value.median_us, value.p95_us, value.worst_us)),
            Some((15, 29, 30))
        );
        metrics.invalidate_frame();
        metrics.record(Sample::default(), false);
        assert_eq!(metrics.first(), None);
        assert_eq!(metrics.skew(), None);
    }

    #[test]
    fn later_submissions_keep_the_first_submission_of_the_surface() {
        let mut metrics = Measurements::default();
        metrics.record(
            Sample {
                ready_us: Some(10),
                local_us: None,
                external_us: Some(25),
                render_us: None,
            },
            true,
        );
        metrics.record(
            Sample {
                ready_us: Some(40),
                local_us: None,
                external_us: Some(90),
                render_us: None,
            },
            false,
        );
        assert_eq!(metrics.first(), Some(15));
        assert_eq!(metrics.skew(), None);
    }
}
