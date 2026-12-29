use serde::Serialize;

const STALL_LIMIT_MS: i64 = 6_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    pub since_ms: Option<i64>,
    pub stalled: bool,
}

pub fn stall_step(waiting: bool, since_ms: Option<i64>, now_ms: i64) -> Step {
    if !waiting {
        return Step {
            since_ms: None,
            stalled: false,
        };
    }
    let since = since_ms.unwrap_or(now_ms);
    if now_ms - since >= STALL_LIMIT_MS {
        Step {
            since_ms: None,
            stalled: true,
        }
    } else {
        Step {
            since_ms: Some(since),
            stalled: false,
        }
    }
}
