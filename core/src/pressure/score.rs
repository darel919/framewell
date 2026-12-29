use super::input::{PressureInput, SignalReading};
use super::level::PressureLevel;
use super::signal::Signal;

const CRITICAL_THERMAL_STATUS: u8 = 4;
const CRITICAL_BATTERY_PCT: f32 = 5.0;
const LOW_BATTERY_PCT: f32 = 25.0;
const LOW_MEMORY_SHARE: f32 = 0.75;
const PERCENT: f32 = 100.0;
const THERMAL_WEIGHT: f32 = 0.45;
const MEMORY_WEIGHT: f32 = 0.25;
const CPU_WEIGHT: f32 = 0.15;
const BATTERY_WEIGHT: f32 = 0.15;
const GPU_WEIGHT: f32 = 0.10;
const NPU_WEIGHT: f32 = 0.10;

#[derive(Debug, Clone, Copy)]
pub struct Weighted {
    signal: Signal,
    weight: f32,
    share: f32,
}

impl Weighted {
    fn contribution(&self) -> f32 {
        self.weight * self.share
    }
}

fn weighted(signal: Signal, weight: f32, share: f32) -> Weighted {
    Weighted {
        signal,
        weight,
        share,
    }
}

pub fn weighted_shares(input: &PressureInput) -> Vec<Weighted> {
    let mut shares = vec![
        weighted(Signal::Thermal, THERMAL_WEIGHT, thermal_share(input)),
        weighted(Signal::Memory, MEMORY_WEIGHT, memory_share(input)),
        weighted(Signal::Cpu, CPU_WEIGHT, unit(input.cpu_load)),
        weighted(Signal::Battery, BATTERY_WEIGHT, battery_share(input)),
    ];
    let gpu = match &input.gpu {
        SignalReading::Available(_) => &input.gpu,
        SignalReading::Unavailable(_) => &input.gpu_frame_share,
    };
    shares.extend(reported_share(Signal::Gpu, GPU_WEIGHT, gpu));
    shares.extend(reported_share(Signal::Npu, NPU_WEIGHT, &input.npu));
    shares
}

fn reported_share(signal: Signal, weight: f32, reading: &SignalReading) -> Option<Weighted> {
    match reading {
        SignalReading::Available(percent) => {
            Some(weighted(signal, weight, unit(*percent / PERCENT)))
        }
        SignalReading::Unavailable(_) => None,
    }
}

pub fn pressure_score(shares: &[Weighted]) -> f32 {
    let total_weight: f32 = shares.iter().map(|share| share.weight).sum();
    let weighted_total: f32 = shares.iter().map(Weighted::contribution).sum();
    (PERCENT * weighted_total / total_weight).clamp(0.0, PERCENT)
}

pub fn forced_cause(input: &PressureInput) -> Option<Signal> {
    if input.thermal_status >= CRITICAL_THERMAL_STATUS {
        Some(Signal::Thermal)
    } else if !input.charging && input.battery_pct < CRITICAL_BATTERY_PCT {
        Some(Signal::Battery)
    } else {
        None
    }
}

pub fn cause(input: &PressureInput, level: PressureLevel, shares: &[Weighted]) -> Option<Signal> {
    if level == PressureLevel::Nominal {
        return None;
    }
    forced_cause(input).or_else(|| top_contributor(shares))
}

fn top_contributor(shares: &[Weighted]) -> Option<Signal> {
    shares
        .iter()
        .max_by(|a, b| a.contribution().total_cmp(&b.contribution()))
        .map(|share| share.signal)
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
