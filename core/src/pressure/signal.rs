use super::input::{PressureInput, SignalReading};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Signal {
    Thermal,
    Memory,
    Cpu,
    Battery,
    Gpu,
    Npu,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnavailableSignal {
    pub signal: Signal,
    pub reason: String,
}

pub fn unavailable_signals(input: &PressureInput) -> Vec<UnavailableSignal> {
    [(Signal::Gpu, &input.gpu), (Signal::Npu, &input.npu)]
        .into_iter()
        .filter_map(|(signal, reading)| match reading {
            SignalReading::Available(_) => None,
            SignalReading::Unavailable(reason) => Some(UnavailableSignal {
                signal,
                reason: reason.clone(),
            }),
        })
        .collect()
}
