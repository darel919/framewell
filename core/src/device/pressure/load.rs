use crate::render::gpu_timing::{self, FrameGpuTime};
use serde::{Deserialize, Serialize};

const NANOS_PER_SECOND: f64 = 1_000_000_000.0;
const PERCENT: f64 = 100.0;
const NO_RATE_REASON: &str = "GPU share needs a positive timeline frame rate";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CpuShareRequest {
    previous_cpu_ms: i64,
    cpu_ms: i64,
    previous_wall_ms: i64,
    wall_ms: i64,
    cores: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuShareRequest {
    timeline_fps: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GpuShare {
    Available(u32),
    Unavailable(String),
}

pub fn cpu_share(request: CpuShareRequest) -> f32 {
    let wall_ms = request.wall_ms - request.previous_wall_ms;
    if wall_ms <= 0 {
        return 0.0;
    }
    let cpu_ms = request.cpu_ms - request.previous_cpu_ms;
    let capacity_ms = wall_ms as f64 * f64::from(request.cores.max(1));
    (cpu_ms as f64 / capacity_ms).clamp(0.0, 1.0) as f32
}

pub fn gpu_frame_share(request: GpuShareRequest) -> Option<GpuShare> {
    gpu_timing::latest().map(|sample| share_of(sample, request.timeline_fps))
}

fn share_of(sample: FrameGpuTime, timeline_fps: f64) -> GpuShare {
    match sample {
        FrameGpuTime::Unavailable(reason) => GpuShare::Unavailable(reason.to_owned()),
        FrameGpuTime::Measured(frame_gpu_ns) if timeline_fps.is_finite() && timeline_fps > 0.0 => {
            let budget_ns = NANOS_PER_SECOND / timeline_fps;
            GpuShare::Available((frame_gpu_ns as f64 / budget_ns * PERCENT).round() as u32)
        }
        FrameGpuTime::Measured(_) => GpuShare::Unavailable(NO_RATE_REASON.to_owned()),
    }
}
