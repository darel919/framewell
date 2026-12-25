use framewell_core::device::call;
use serde_json::{Value, json};

fn run(request: Value) -> Value {
    call(request).expect("device request succeeds")
}

#[test]
fn cpu_share_is_app_cpu_time_over_wall_time_and_cores() {
    let share = run(json!({
        "op": "cpuShare",
        "previousCpuMs": 1_000,
        "cpuMs": 1_500,
        "previousWallMs": 10_000,
        "wallMs": 11_000,
        "cores": 4,
    }));
    let share = share.as_f64().expect("share is a number");
    assert!((share - 0.125).abs() < 1e-6, "share was {share}");
}

#[test]
fn cpu_share_is_zero_when_no_wall_time_has_passed() {
    let share = run(json!({
        "op": "cpuShare",
        "previousCpuMs": 1_000,
        "cpuMs": 1_500,
        "previousWallMs": 10_000,
        "wallMs": 10_000,
        "cores": 4,
    }));
    assert_eq!(share.as_f64(), Some(0.0));
}

#[test]
fn gpu_share_is_frame_gpu_time_over_one_timeline_frame() {
    let share = run(json!({
        "op": "gpuShare",
        "frameGpuNs": 8_000_000,
        "timelineFps": 25.0,
    }));
    assert_eq!(share, json!(20));
}

#[test]
fn gpu_share_is_unavailable_without_a_measurement() {
    let share = run(json!({
        "op": "gpuShare",
        "frameGpuNs": null,
        "timelineFps": 25.0,
    }));
    assert_eq!(share, Value::Null);
}
