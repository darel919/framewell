use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Idle,
    Running,
    Paused,
    Blocked,
    Failed,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Settlement {
    pub keeps_job: bool,
    pub discards_output: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LaunchStep {
    Resume,
    PauseAfterCrash,
    Ignore,
}

pub fn settle(kind: Kind) -> Settlement {
    Settlement {
        keeps_job: kind == Kind::Paused,
        discards_output: kind == Kind::Failed,
    }
}

pub fn timeout_pauses(timed_out: bool, pipeline_finished: bool) -> bool {
    timed_out && !pipeline_finished
}

pub fn launch_step(crashed: bool, busy: bool, has_pending: bool) -> LaunchStep {
    if busy || !has_pending {
        LaunchStep::Ignore
    } else if crashed {
        LaunchStep::PauseAfterCrash
    } else {
        LaunchStep::Resume
    }
}
