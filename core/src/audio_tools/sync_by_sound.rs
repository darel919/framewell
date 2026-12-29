use super::envelope::Envelope;
use crate::model::Us;
use serde::Serialize;

const SILENT_PEAK: f32 = 0.001;
const MIN_OVERLAP_US: Us = 2_000_000;
const PEAK_EXCLUSION_US: Us = 250_000;
const MIN_CORRELATION: f64 = 0.4;
const MIN_MARGIN: f64 = 0.15;
const MIN_VARIANCE_PER_SQUARE_FRAME: f64 = 1e-12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SyncRefusal {
    Silent,
    NoOverlap,
    NoMatch,
    Ambiguous,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(
    tag = "status",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SyncResult {
    Aligned { shift_us: Us, confidence: f32 },
    Refused { reason: SyncRefusal },
}

pub fn estimate_sync(
    reference: &Envelope,
    target: &Envelope,
    max_lag_us: Us,
) -> Result<SyncResult, String> {
    if reference.hop_us != target.hop_us {
        return Err("Envelopes must share one hop".to_owned());
    }
    if peak(reference) < SILENT_PEAK || peak(target) < SILENT_PEAK {
        return Ok(SyncResult::Refused {
            reason: SyncRefusal::Silent,
        });
    }
    let scores = lag_scores(reference, target, max_lag_us);
    Ok(best_alignment(&scores, reference, target))
}

fn lag_scores(reference: &Envelope, target: &Envelope, max_lag_us: Us) -> Vec<(i64, f64)> {
    let hop = reference.hop_us;
    let longest = reference.values.len().max(target.values.len()) as Us;
    let max_lag = (max_lag_us / hop).clamp(0, longest);
    let shorter = reference.values.len().min(target.values.len());
    let min_overlap = shorter.min(usize::try_from(MIN_OVERLAP_US / hop).unwrap_or(0));
    (-max_lag..=max_lag)
        .map(|lag| {
            let score = correlation_at(&reference.values, &target.values, lag, min_overlap);
            (lag, score)
        })
        .filter(|(_, score)| !score.is_nan())
        .collect()
}

fn best_alignment(scores: &[(i64, f64)], reference: &Envelope, target: &Envelope) -> SyncResult {
    let Some((best_lag, peak_score)) = first_best(scores) else {
        return SyncResult::Refused {
            reason: SyncRefusal::NoOverlap,
        };
    };
    if peak_score < MIN_CORRELATION {
        return SyncResult::Refused {
            reason: SyncRefusal::NoMatch,
        };
    }
    let exclusion = PEAK_EXCLUSION_US / reference.hop_us;
    let runner_up = scores
        .iter()
        .filter(|(lag, _)| (lag - best_lag).abs() > exclusion)
        .map(|&(_, score)| score)
        .reduce(f64::max)
        .unwrap_or(0.0);
    let margin = peak_score - runner_up.max(0.0);
    if margin < MIN_MARGIN {
        return SyncResult::Refused {
            reason: SyncRefusal::Ambiguous,
        };
    }
    SyncResult::Aligned {
        shift_us: reference.start_us - target.start_us + best_lag * reference.hop_us,
        confidence: (margin as f32).clamp(0.0, 1.0),
    }
}

fn first_best(scores: &[(i64, f64)]) -> Option<(i64, f64)> {
    scores
        .iter()
        .copied()
        .reduce(|best, next| if next.1 > best.1 { next } else { best })
}

fn peak(envelope: &Envelope) -> f32 {
    envelope
        .values
        .iter()
        .fold(0.0_f32, |maximum, &value| maximum.max(value))
}

fn correlation_at(reference: &[f32], target: &[f32], lag: i64, min_overlap: usize) -> f64 {
    let mut sums = OverlapSums::default();
    let first = (-lag).max(0);
    let last = (target.len() as i64).min(reference.len() as i64 - lag);
    for index in first..last {
        let x = f64::from(target[index as usize]);
        let y = f64::from(reference[(index + lag) as usize]);
        sums.add(x, y);
    }
    if sums.count < min_overlap {
        f64::NAN
    } else {
        sums.correlation()
    }
}

#[derive(Default)]
struct OverlapSums {
    count: usize,
    sum_x: f64,
    sum_y: f64,
    sum_xx: f64,
    sum_yy: f64,
    sum_xy: f64,
}

impl OverlapSums {
    fn add(&mut self, x: f64, y: f64) {
        self.count += 1;
        self.sum_x += x;
        self.sum_y += y;
        self.sum_xx += x * x;
        self.sum_yy += y * y;
        self.sum_xy += x * y;
    }

    fn correlation(&self) -> f64 {
        let n = self.count as f64;
        let variance_x = n * self.sum_xx - self.sum_x * self.sum_x;
        let variance_y = n * self.sum_yy - self.sum_y * self.sum_y;
        let floor = n * n * MIN_VARIANCE_PER_SQUARE_FRAME;
        if variance_x <= floor || variance_y <= floor {
            return 0.0;
        }
        (n * self.sum_xy - self.sum_x * self.sum_y) / (variance_x * variance_y).sqrt()
    }
}
