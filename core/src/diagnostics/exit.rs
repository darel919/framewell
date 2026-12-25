use serde::{Deserialize, Serialize};

const REASON_LOW_MEMORY: i32 = 3;
const REASON_CRASH: i32 = 4;
const REASON_CRASH_NATIVE: i32 = 5;
const REASON_ANR: i32 = 6;
const REASON_USER_REQUESTED: i32 = 10;
const REASON_USER_STOPPED: i32 = 11;
const USER_STOPPED_API_LEVEL: i32 = 34;
const LOW_MEMORY_EXITS_BEFORE_HOLD: i32 = 2;
const APP_FAULTS_BEFORE_HOLD: i32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExitCause {
    CleanShutdown,
    JavaCrash,
    NativeCrash,
    Anr,
    LowMemory,
    UserStopped,
    Unknown,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Evidence {
    uncaught_marker: bool,
    reason: Option<i32>,
    clean_shutdown: bool,
    api_level: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Earlier {
    cause: ExitCause,
    consecutive_low_memory_exits: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Streak {
    cause: ExitCause,
    #[serde(default)]
    earlier: Option<Earlier>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AppFaultEarlier {
    #[serde(default)]
    consecutive_app_faults: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppFaultStreak {
    cause: ExitCause,
    #[serde(default)]
    opened_project: bool,
    #[serde(default)]
    earlier: Option<AppFaultEarlier>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reopen {
    consecutive_low_memory_exits: i32,
    #[serde(default)]
    consecutive_app_faults: i32,
}

pub fn classify(evidence: &Evidence) -> ExitCause {
    match evidence.reason {
        Some(REASON_CRASH) => ExitCause::JavaCrash,
        Some(REASON_CRASH_NATIVE) => ExitCause::NativeCrash,
        Some(REASON_ANR) => ExitCause::Anr,
        Some(REASON_LOW_MEMORY) => ExitCause::LowMemory,
        _ if is_user_stop(evidence) => ExitCause::UserStopped,
        _ if evidence.uncaught_marker => ExitCause::JavaCrash,
        _ if evidence.clean_shutdown => ExitCause::CleanShutdown,
        _ => ExitCause::Unknown,
    }
}

fn is_user_stop(evidence: &Evidence) -> bool {
    evidence.reason == Some(REASON_USER_REQUESTED)
        || (evidence.api_level >= USER_STOPPED_API_LEVEL
            && evidence.reason == Some(REASON_USER_STOPPED))
}

pub fn is_app_fault(cause: ExitCause) -> bool {
    matches!(
        cause,
        ExitCause::JavaCrash | ExitCause::NativeCrash | ExitCause::Anr
    )
}

impl Streak {
    pub fn next_count(self) -> i32 {
        match (self.cause, self.earlier) {
            (
                ExitCause::LowMemory,
                Some(Earlier {
                    cause: ExitCause::LowMemory,
                    consecutive_low_memory_exits,
                }),
            ) => consecutive_low_memory_exits + 1,
            (ExitCause::LowMemory, _) => 1,
            _ => 0,
        }
    }
}

impl AppFaultStreak {
    pub fn next_count(self) -> i32 {
        let earlier_faults = self
            .earlier
            .map_or(0, |earlier| earlier.consecutive_app_faults);
        if is_app_fault(self.cause) {
            earlier_faults + 1
        } else if self.opened_project {
            0
        } else {
            earlier_faults
        }
    }
}

impl Reopen {
    pub fn reopens(&self) -> bool {
        self.consecutive_low_memory_exits < LOW_MEMORY_EXITS_BEFORE_HOLD
            && self.consecutive_app_faults < APP_FAULTS_BEFORE_HOLD
    }
}
