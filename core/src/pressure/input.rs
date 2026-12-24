use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PressureInput {
    pub thermal_status: u8,
    pub thermal_headroom: Option<f32>,
    pub cpu_load: f32,
    pub mem_available_fraction: f32,
    pub low_memory: bool,
    pub battery_drain_pct_per_hour: f32,
    pub battery_pct: f32,
    pub charging: bool,
}
