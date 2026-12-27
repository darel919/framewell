use super::signal::{Depth, Signal};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cadence {
    Paused,
    Playback,
}

impl Cadence {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "paused" => Self::Paused,
            "playback" => Self::Playback,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Paused => "paused",
            Self::Playback => "playback",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultStatus {
    Unmeasured,
}

impl FaultStatus {
    pub fn name(self) -> &'static str {
        match self {
            Self::Unmeasured => "unmeasured",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    pub sequence_id: String,
    pub sequence_revision: u64,
    pub time_us: i64,
    pub frame_index: i64,
    pub timebase: (u32, u32),
    pub source_ids: Vec<String>,
    pub plan_hash: u64,
    pub stages: Vec<&'static str>,
    pub cadence: Cadence,
    pub signal: Option<Signal>,
    pub precision: Option<Depth>,
    pub sampled_extent: (usize, usize),
    pub fault: FaultStatus,
}

pub fn frame_index(time_us: i64, timebase: (u32, u32)) -> i64 {
    let (numerator, denominator) = timebase;
    let fps = f64::from(numerator) / f64::from(denominator.max(1));
    (time_us as f64 * fps / 1_000_000.0).round() as i64
}
