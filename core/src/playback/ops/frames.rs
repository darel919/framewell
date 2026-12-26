use crate::playback::frame_timing;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    FrameTiming {
        frame_times_ms: Vec<i64>,
        preview_fps: f32,
    },
    BelowTimeline {
        realtime_fps: Option<f32>,
        timeline_fps: f32,
    },
}

pub fn call(request: Request) -> Result<Value, String> {
    Ok(match request {
        Request::FrameTiming {
            frame_times_ms,
            preview_fps,
        } => json!(frame_timing::measure(&frame_times_ms, preview_fps)?),
        Request::BelowTimeline {
            realtime_fps,
            timeline_fps,
        } => json!(frame_timing::below_timeline(realtime_fps, timeline_fps)),
    })
}
