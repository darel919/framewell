use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Master {
    Sdr,
    Pq,
    Hlg,
    Mixed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Signal {
    #[default]
    Unavailable,
    Sdr8,
    SdrSimulation8,
    Pq10,
    Hlg10,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum OutputPath {
    Unavailable,
    Sdr,
    Pq,
    Hlg,
    PqInSdr,
    HlgInSdr,
    MixedInSdr,
}

pub fn output_path(
    master: Master,
    signal: Signal,
    pq_surface: bool,
    hlg_surface: bool,
) -> OutputPath {
    match (master, signal) {
        (Master::Sdr, Signal::Sdr8) => OutputPath::Sdr,
        (Master::Pq, Signal::Pq10) if pq_surface => OutputPath::Pq,
        (Master::Hlg, Signal::Hlg10) if hlg_surface => OutputPath::Hlg,
        (Master::Pq, Signal::SdrSimulation8) => OutputPath::PqInSdr,
        (Master::Hlg, Signal::SdrSimulation8) => OutputPath::HlgInSdr,
        (Master::Mixed, Signal::SdrSimulation8) => OutputPath::MixedInSdr,
        _ => OutputPath::Unavailable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_matching_verified_hdr_surfaces_accept_hdr_frames() {
        assert_eq!(
            output_path(Master::Sdr, Signal::Sdr8, true, true),
            OutputPath::Sdr
        );
        assert_eq!(
            output_path(Master::Pq, Signal::Pq10, true, false),
            OutputPath::Pq
        );
        assert_eq!(
            output_path(Master::Hlg, Signal::Hlg10, false, true),
            OutputPath::Hlg
        );
        assert_eq!(
            output_path(Master::Pq, Signal::Pq10, false, true),
            OutputPath::Unavailable
        );
        assert_eq!(
            output_path(Master::Hlg, Signal::SdrSimulation8, false, false),
            OutputPath::HlgInSdr
        );
        assert_eq!(
            output_path(Master::Pq, Signal::SdrSimulation8, true, false),
            OutputPath::PqInSdr
        );
    }
}
