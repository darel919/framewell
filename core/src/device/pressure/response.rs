use crate::device::level::Level;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const RELEASE_AFTER_CALM_SAMPLES: u32 = 3;
const BACKGROUND_DELAY_MS: u32 = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Response {
    SlowBackgroundWork,
    LowerPreviewStep,
    PauseMlJobs,
    PauseExportAtCheckpoint,
}

impl Response {
    const ALL: [Response; 4] = [
        Response::SlowBackgroundWork,
        Response::LowerPreviewStep,
        Response::PauseMlJobs,
        Response::PauseExportAtCheckpoint,
    ];

    fn engages_at(self) -> Level {
        match self {
            Response::SlowBackgroundWork => Level::Warn,
            Response::LowerPreviewStep | Response::PauseMlJobs => Level::Reduce,
            Response::PauseExportAtCheckpoint => Level::Pause,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResponseState {
    pub active: BTreeSet<Response>,
    pub calm_runs: BTreeMap<Response, u32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StepRequest {
    pub state: ResponseState,
    pub level: Level,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkSchedule {
    background_delay_ms: u32,
    pause_ml: bool,
}

impl ResponseState {
    pub fn work(&self) -> WorkSchedule {
        WorkSchedule {
            background_delay_ms: if self.active.contains(&Response::SlowBackgroundWork) {
                BACKGROUND_DELAY_MS
            } else {
                0
            },
            pause_ml: self.active.contains(&Response::PauseMlJobs),
        }
    }
}

pub fn step_responses(mut state: ResponseState, level: Level) -> ResponseState {
    for response in Response::ALL {
        if level >= response.engages_at() {
            engage(&mut state, response);
        } else {
            calm(&mut state, response);
        }
    }
    state
}

fn engage(state: &mut ResponseState, response: Response) {
    state.active.insert(response);
    state.calm_runs.remove(&response);
}

fn calm(state: &mut ResponseState, response: Response) {
    if !state.active.contains(&response) {
        return;
    }
    let run = state
        .calm_runs
        .get(&response)
        .copied()
        .unwrap_or(0)
        .saturating_add(1);
    if run < RELEASE_AFTER_CALM_SAMPLES {
        state.calm_runs.insert(response, run);
    } else {
        state.active.remove(&response);
        state.calm_runs.remove(&response);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pressure_responses_engage_by_level_and_release_after_three_calm_samples() {
        let initial = ResponseState {
            active: BTreeSet::new(),
            calm_runs: BTreeMap::new(),
        };
        let warned = step_responses(initial, Level::Warn);
        assert_eq!(
            warned.active,
            BTreeSet::from([Response::SlowBackgroundWork])
        );
        assert_eq!(warned.work().background_delay_ms, BACKGROUND_DELAY_MS);
        assert!(!warned.work().pause_ml);

        let reduced = step_responses(warned, Level::Reduce);
        assert!(reduced.active.contains(&Response::LowerPreviewStep));
        assert!(reduced.active.contains(&Response::PauseMlJobs));

        let paused = step_responses(reduced, Level::Pause);
        assert!(paused.active.contains(&Response::PauseExportAtCheckpoint));
        let first_calm = step_responses(paused, Level::Nominal);
        let second_calm = step_responses(first_calm, Level::Nominal);
        assert_eq!(second_calm.active.len(), Response::ALL.len());

        let recovered = step_responses(second_calm, Level::Nominal);
        assert!(recovered.active.is_empty());
        assert!(recovered.calm_runs.is_empty());
        assert_eq!(recovered.work().background_delay_ms, 0);
        assert!(!recovered.work().pause_ml);
    }
}
