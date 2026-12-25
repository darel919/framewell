mod effect_health;
mod fallback;
mod frame_timing;
mod overlay;
mod stack;
mod tracks;

use crate::model::{Clip, Project, Us};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Request {
    FallbackCovers {
        project: Box<Project>,
        window_start_us: Us,
        window_end_us: Us,
    },
    FrameTiming {
        frame_times_ms: Vec<i64>,
        preview_fps: f32,
    },
    BelowTimeline {
        realtime_fps: Option<f32>,
        timeline_fps: f32,
    },
    UnavailableEffects {
        clip: Box<Clip>,
        fallback_active: bool,
        adjustment_layers_above: Vec<Clip>,
    },
    FaultReason {
        message: Option<String>,
        kind: String,
    },
    OverlayTrack {
        project: Box<Project>,
        clip: Box<Clip>,
        selected_track_id: Option<String>,
    },
    LayerStack {
        project: Box<Project>,
        window_start_us: Us,
        window_end_us: Us,
    },
}

pub fn call(request: Value) -> Result<Value, String> {
    let request: Request = serde_json::from_value(request).map_err(|e| e.to_string())?;
    Ok(match request {
        Request::LayerStack {
            project,
            window_start_us,
            window_end_us,
        } => json!(stack::layer_stack(
            &project,
            window_start_us,
            window_end_us
        )?),
        Request::FallbackCovers {
            project,
            window_start_us,
            window_end_us,
        } => json!(fallback::covers(&project, window_start_us, window_end_us)?),
        Request::FrameTiming {
            frame_times_ms,
            preview_fps,
        } => json!(frame_timing::measure(&frame_times_ms, preview_fps)?),
        Request::BelowTimeline {
            realtime_fps,
            timeline_fps,
        } => json!(frame_timing::below_timeline(realtime_fps, timeline_fps)),
        Request::UnavailableEffects {
            clip,
            fallback_active,
            adjustment_layers_above,
        } => json!(effect_health::unavailable_effects(
            &clip,
            fallback_active,
            &adjustment_layers_above,
        )),
        Request::FaultReason { message, kind } => {
            json!(effect_health::fault_reason(message.as_deref(), &kind))
        }
        Request::OverlayTrack {
            project,
            clip,
            selected_track_id,
        } => json!(overlay::overlay_track(
            &project,
            &clip,
            selected_track_id.as_deref(),
        )),
    })
}
