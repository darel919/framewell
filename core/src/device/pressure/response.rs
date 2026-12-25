use crate::device::level::Level;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const RELEASE_AFTER_CALM_SAMPLES: u32 = 3;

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
    let run = state.calm_runs.get(&response).copied().unwrap_or(0) + 1;
    if run < RELEASE_AFTER_CALM_SAMPLES {
        state.calm_runs.insert(response, run);
    } else {
        state.active.remove(&response);
        state.calm_runs.remove(&response);
    }
}
