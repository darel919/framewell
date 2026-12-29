use serde::Serialize;

const BELOW_TIMELINE_TOLERANCE_FPS: f32 = 1.5;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameTiming {
    pub realtime_fps: Option<f32>,
    pub dropped_frames: i32,
}

pub fn measure(frame_times_ms: &[i64], preview_fps: f32) -> Result<FrameTiming, String> {
    if preview_fps.is_nan() || preview_fps <= 0.0 {
        return Err("preview frame rate must be positive".into());
    }
    let span_ms = match frame_times_ms {
        [first, .., last] => last.wrapping_sub(*first),
        _ => 0,
    };
    let realtime_fps = if span_ms > 0 {
        let intervals = frame_times_ms.len().saturating_sub(1) as f32;
        Some(intervals * 1000.0 / span_ms as f32)
    } else {
        None
    };
    let interval_ms = 1000.0 / preview_fps;
    let mut dropped_frames: i32 = 0;
    for pair in frame_times_ms.windows(2) {
        let intervals = pair[1].wrapping_sub(pair[0]) as f32 / interval_ms;
        dropped_frames = dropped_frames.saturating_add(missed_frames(intervals)?);
    }
    Ok(FrameTiming {
        realtime_fps,
        dropped_frames,
    })
}

pub fn below_timeline(realtime_fps: Option<f32>, timeline_fps: f32) -> bool {
    realtime_fps.is_some_and(|fps| fps < timeline_fps - BELOW_TIMELINE_TOLERANCE_FPS)
}

fn missed_frames(intervals_elapsed: f32) -> Result<i32, String> {
    if intervals_elapsed.is_nan() {
        return Err("Cannot round NaN value.".into());
    }
    Ok(round_half_up(intervals_elapsed).saturating_sub(1).max(0))
}

fn round_half_up(value: f32) -> i32 {
    (f64::from(value) + 0.5).floor() as i32
}
