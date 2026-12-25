use serde::Deserialize;

const RUNNING_CRITICAL_TRIM_LEVEL: i32 = 15;
const RUNNING_RETAINED_PERCENT: i64 = 50;

#[derive(Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReleaseEvent {
    ProjectClosed,
    Backgrounded,
    MemoryTrim,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseRequest {
    event: ReleaseEvent,
    #[serde(default)]
    trim_level: i32,
}

pub fn retained_percent(request: &ReleaseRequest) -> i64 {
    match request.event {
        ReleaseEvent::ProjectClosed | ReleaseEvent::Backgrounded => 0,
        ReleaseEvent::MemoryTrim if request.trim_level < RUNNING_CRITICAL_TRIM_LEVEL => {
            RUNNING_RETAINED_PERCENT
        }
        ReleaseEvent::MemoryTrim => 0,
    }
}
