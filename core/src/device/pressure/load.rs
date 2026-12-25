use serde::Deserialize;

const NANOS_PER_SECOND: f64 = 1_000_000_000.0;
const PERCENT: f64 = 100.0;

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
    frame_gpu_ns: Option<u64>,
    timeline_fps: f64,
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

pub fn gpu_frame_share(request: GpuShareRequest) -> Option<u32> {
    let frame_gpu_ns = request.frame_gpu_ns?;
    let fps = request.timeline_fps;
    if !fps.is_finite() || fps <= 0.0 {
        return None;
    }
    let budget_ns = NANOS_PER_SECOND / fps;
    Some((frame_gpu_ns as f64 / budget_ns * PERCENT).round() as u32)
}
