use serde::{Deserialize, Serialize};

const MIN_STABLE_ESTIMATES: usize = 3;
const MAX_STABLE_SPREAD: f32 = 1.25;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfidenceRequest {
    pub estimates: Vec<Option<f32>>,
}

#[derive(Serialize)]
pub enum Confidence {
    None,
    Low,
    Medium,
    High,
}

pub fn time_to_failure_confidence(estimates: &[Option<f32>]) -> Confidence {
    let run: Vec<f32> = estimates
        .iter()
        .rev()
        .map_while(|estimate| *estimate)
        .collect();
    if run.is_empty() {
        return Confidence::None;
    }
    if run.len() < MIN_STABLE_ESTIMATES {
        return Confidence::Low;
    }
    let max = run.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let min = run.iter().copied().fold(f32::INFINITY, f32::min);
    if max <= min * MAX_STABLE_SPREAD {
        Confidence::High
    } else {
        Confidence::Medium
    }
}
