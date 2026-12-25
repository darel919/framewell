mod effect_health;
mod engine;
mod fallback;
mod frame_timing;
mod mix;
mod overlay;
mod position;
mod stall;
mod timeline;
mod tracks;

use crate::model::{Clip, Project, Us};
use serde::Deserialize;
use serde_json::{Value, json};
use timeline::Timeline;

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
    TimelineIndex {
        timeline: Timeline,
        time_us: Us,
    },
    TimelineOffsetMs {
        timeline: Timeline,
        index: usize,
        time_us: Us,
    },
    TimelineProjectUs {
        timeline: Timeline,
        index: usize,
        position_ms: i64,
    },
    StillDurationMs {
        duration_us: Us,
    },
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
    EngineStep {
        situation: engine::Situation,
    },
    NeedsLayering {
        project: Box<Project>,
    },
    Attenuation {
        clip_gain_db: f32,
        track_gain_db: f32,
    },
    DriftToleranceUs {
        fps_num: u32,
        fps_den: u32,
    },
    NeedsRealign {
        position_us: Us,
        master_us: Us,
        tolerance_us: Us,
    },
    PlaybackRate {
        clip: Box<Clip>,
    },
}

pub fn call(request: Value) -> Result<Value, String> {
    let request: Request = serde_json::from_value(request).map_err(|e| e.to_string())?;
    Ok(match request {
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
        Request::TimelineIndex { timeline, time_us } => json!(timeline.index_at(time_us)),
        Request::TimelineOffsetMs {
            timeline,
            index,
            time_us,
        } => json!(timeline.offset_ms(index, time_us)?),
        Request::TimelineProjectUs {
            timeline,
            index,
            position_ms,
        } => json!(timeline.project_us(index, position_ms)?),
        Request::StillDurationMs { duration_us } => {
            json!(timeline::still_duration_ms(duration_us))
        }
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
        Request::EngineStep { situation } => json!(engine::step(situation)),
        Request::NeedsLayering { project } => json!(engine::needs_layering(&project)),
        Request::Attenuation {
            clip_gain_db,
            track_gain_db,
        } => json!(mix::attenuation(clip_gain_db, track_gain_db)),
        Request::DriftToleranceUs { fps_num, fps_den } => {
            json!(mix::drift_tolerance_us(fps_num, fps_den))
        }
        Request::NeedsRealign {
            position_us,
            master_us,
            tolerance_us,
        } => json!(mix::needs_realign(position_us, master_us, tolerance_us)),
        Request::PlaybackRate { clip } => json!(mix::playback_rate(&clip)),
    })
}
