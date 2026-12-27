use framewell_core::device::call as device_call;
use framewell_core::pressure::{
    PressureInput, PressureLevel, PressureMonitor, Signal, SignalReading, UnavailableSignal,
};
use serde_json::json;

const GPU_REASON: &str = "GPU busy counter cannot be read";
const NPU_REASON: &str = "no NPU route";

fn unavailable(reason: &str) -> SignalReading {
    SignalReading::Unavailable(reason.to_owned())
}

fn input(thermal_status: u8, gpu: SignalReading, npu: SignalReading) -> PressureInput {
    PressureInput {
        thermal_status,
        thermal_headroom: None,
        cpu_load: 0.0,
        mem_available_fraction: 1.0,
        low_memory: false,
        battery_drain_pct_per_hour: 0.0,
        battery_pct: 100.0,
        charging: true,
        gpu,
        gpu_frame_share: SignalReading::default(),
        npu,
    }
}

#[test]
fn frame_share_contributes_only_when_the_busy_counter_is_unavailable() {
    let mut sample = input(0, unavailable(GPU_REASON), unavailable(NPU_REASON));
    let without = PressureMonitor::default().update(sample.clone()).score;
    sample.gpu_frame_share = SignalReading::Available(100.0);
    let fallback = PressureMonitor::default().update(sample.clone());
    assert!(fallback.score > without);
    assert!(
        fallback
            .unavailable
            .iter()
            .any(|entry| entry.signal == Signal::Gpu)
    );
    sample.gpu = SignalReading::Available(0.0);
    assert_eq!(PressureMonitor::default().update(sample).score, 0.0);
}

#[test]
fn warning_names_the_signal_that_drives_it_and_lists_unreported_signals_with_reasons() {
    let warm = PressureInput {
        mem_available_fraction: 0.9,
        ..input(3, unavailable(GPU_REASON), SignalReading::Available(10.0))
    };
    let pressure = PressureMonitor::default().update(warm);
    assert_eq!(pressure.level, PressureLevel::Warn);
    assert_eq!(pressure.reason, Some(Signal::Thermal));
    assert_eq!(
        pressure.unavailable,
        vec![UnavailableSignal {
            signal: Signal::Gpu,
            reason: GPU_REASON.to_owned(),
        }]
    );
}

#[test]
fn low_memory_can_raise_the_export_response_to_pause_at_a_checkpoint() {
    let input_for = |low_memory| PressureInput {
        thermal_status: 3,
        cpu_load: 1.0,
        mem_available_fraction: 0.5,
        low_memory,
        battery_pct: 15.0,
        charging: false,
        gpu: SignalReading::Available(100.0),
        npu: SignalReading::Available(100.0),
        ..input(3, SignalReading::default(), SignalReading::default())
    };
    let without_low_memory_signal = PressureMonitor::default().update(input_for(false));
    let with_low_memory_signal = PressureMonitor::default().update(input_for(true));
    assert_eq!(without_low_memory_signal.level, PressureLevel::Reduce);
    assert_eq!(with_low_memory_signal.level, PressureLevel::Pause);

    let response = |level| {
        device_call(json!({
            "op": "responseStep",
            "state": {"active": [], "calmRuns": {}},
            "level": serde_json::to_value(level).expect("pressure level serializes"),
        }))
        .expect("device response updates")
    };
    let reduced = response(without_low_memory_signal.level);
    let paused = response(with_low_memory_signal.level);
    assert!(
        !reduced["active"]
            .as_array()
            .expect("active responses serialize as an array")
            .contains(&json!("PauseExportAtCheckpoint"))
    );
    assert!(
        paused["active"]
            .as_array()
            .expect("active responses serialize as an array")
            .contains(&json!("PauseExportAtCheckpoint"))
    );
}

#[test]
fn critical_heat_pauses_for_heat_and_a_nominal_device_names_no_reason() {
    let hot = input(4, unavailable(GPU_REASON), unavailable(NPU_REASON));
    let pressure = PressureMonitor::default().update(hot);
    assert_eq!(pressure.level, PressureLevel::Pause);
    assert_eq!(pressure.reason, Some(Signal::Thermal));

    let idle = input(0, unavailable(GPU_REASON), unavailable(NPU_REASON));
    let pressure = PressureMonitor::default().update(idle);
    assert_eq!(pressure.level, PressureLevel::Nominal);
    assert_eq!(pressure.reason, None);
    assert_eq!(pressure.unavailable.len(), 2);
}
