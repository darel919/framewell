use super::input::PressureInput;

const CRITICAL_THERMAL_STATUS: u8 = 4;
const CRITICAL_BATTERY_PCT: f32 = 5.0;
const LOW_BATTERY_PCT: f32 = 25.0;
const LOW_MEMORY_SHARE: f32 = 0.75;
const THERMAL_WEIGHT: f32 = 0.45;
const MEMORY_WEIGHT: f32 = 0.25;
const CPU_WEIGHT: f32 = 0.15;
const BATTERY_WEIGHT: f32 = 0.15;

pub fn pressure_score(input: &PressureInput) -> f32 {
    let weighted = THERMAL_WEIGHT * thermal_share(input)
        + MEMORY_WEIGHT * memory_share(input)
        + CPU_WEIGHT * unit(input.cpu_load)
        + BATTERY_WEIGHT * battery_share(input);
    (100.0 * weighted).clamp(0.0, 100.0)
}

pub fn forced_pause(input: &PressureInput) -> bool {
    input.thermal_status >= CRITICAL_THERMAL_STATUS
        || (!input.charging && input.battery_pct < CRITICAL_BATTERY_PCT)
}

pub fn minutes_to_failure(input: &PressureInput) -> Option<f32> {
    let drain = input.battery_drain_pct_per_hour;
    let remaining = input.battery_pct;
    if input.charging || !drain.is_finite() || drain <= 0.0 || !remaining.is_finite() {
        return None;
    }
    Some(remaining.max(0.0) / drain * 60.0)
}

fn thermal_share(input: &PressureInput) -> f32 {
    let status = match input.thermal_status {
        0 => 0.0,
        1 => 0.2,
        2 => 0.55,
        3 => 0.85,
        _ => 1.0,
    };
    input
        .thermal_headroom
        .map_or(status, |headroom| status.max(unit(headroom)))
}

fn memory_share(input: &PressureInput) -> f32 {
    let shortfall = if input.mem_available_fraction.is_finite() {
        1.0 - input.mem_available_fraction.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if input.low_memory {
        shortfall.max(LOW_MEMORY_SHARE)
    } else {
        shortfall
    }
}

fn battery_share(input: &PressureInput) -> f32 {
    if input.charging {
        0.0
    } else {
        unit((LOW_BATTERY_PCT - input.battery_pct) / (LOW_BATTERY_PCT - CRITICAL_BATTERY_PCT))
    }
}

fn unit(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}
