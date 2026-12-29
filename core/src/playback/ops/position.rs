use crate::model::Us;
use crate::playback::{position, stall};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    WindowPosition {
        window_start_us: Us,
        window_duration_us: Us,
        position_ms: i64,
    },
    WindowOffsetMs {
        origin_us: Us,
        position_us: Us,
    },
    IsAtEnd {
        position_ms: i64,
        duration_ms: Option<i64>,
    },
    StallStep {
        waiting: bool,
        since_ms: Option<i64>,
        now_ms: i64,
    },
}

pub fn call(request: Request) -> Result<Value, String> {
    Ok(match request {
        Request::WindowPosition {
            window_start_us,
            window_duration_us,
            position_ms,
        } => json!(position::window_position(
            window_start_us,
            window_duration_us,
            position_ms
        )),
        Request::WindowOffsetMs {
            origin_us,
            position_us,
        } => json!(position::window_offset_ms(origin_us, position_us)),
        Request::IsAtEnd {
            position_ms,
            duration_ms,
        } => json!(position::is_at_end(position_ms, duration_ms)),
        Request::StallStep {
            waiting,
            since_ms,
            now_ms,
        } => json!(stall::stall_step(waiting, since_ms, now_ms)),
    })
}
