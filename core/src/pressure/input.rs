use serde::Deserialize;

const NOT_REPORTED: &str = "not reported by the device";

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SignalReading {
    Available(f32),
    Unavailable(String),
}

impl Default for SignalReading {
    fn default() -> Self {
        Self::Unavailable(NOT_REPORTED.to_owned())
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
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
    #[serde(default)]
    pub gpu: SignalReading,
    #[serde(default)]
    pub gpu_frame_share: SignalReading,
    #[serde(default)]
    pub npu: SignalReading,
}
