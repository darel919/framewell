use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Master {
    Sdr,
    Pq,
    Hlg,
    Mixed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HdrTransfer {
    Pq = 1,
    Hlg = 2,
}

impl HdrTransfer {
    #[cfg(target_os = "android")]
    pub fn from_request(request: i32) -> Option<Self> {
        match request {
            1 => Some(Self::Pq),
            2 => Some(Self::Hlg),
            _ => None,
        }
    }

    pub fn for_display(master: Master, types: &[i32]) -> Option<Self> {
        match master {
            Master::Pq if types.iter().any(|kind| matches!(kind, 2 | 4)) => Some(Self::Pq),
            Master::Hlg if types.contains(&3) => Some(Self::Hlg),
            _ => None,
        }
    }

    fn signal(self) -> Signal {
        match self {
            Self::Pq => Signal::Pq10,
            Self::Hlg => Signal::Hlg10,
        }
    }

    pub fn dataspace(self) -> i32 {
        match self {
            Self::Pq => 163_971_072,
            Self::Hlg => 168_165_376,
        }
    }

    pub fn path(self, master: Master) -> OutputPath {
        output_path(master, self.signal(), self == Self::Pq, self == Self::Hlg)
    }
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
