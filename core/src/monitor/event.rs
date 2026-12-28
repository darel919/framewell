use super::identity::FrameId;
use super::measurements::Sample;
use super::state::{Display, Ticket};
use super::{FrameRate, Master, MonitorSource, Picture, SdrViewing, Signal};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(
    tag = "event",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Event {
    Discover {
        host: i32,
        active: bool,
        displays: Vec<Display>,
        reported_displays: Vec<Display>,
        connection_changed: Option<i32>,
    },
    Program {
        key: Option<String>,
        picture: Option<Picture>,
        master: Master,
        signal: Signal,
        hdr_route: bool,
        rate: Option<FrameRate>,
        source: MonitorSource,
        #[serde(skip)]
        identity: Option<FrameId>,
    },
    Viewing {
        viewing: SdrViewing,
    },
    Matching {
        enabled: bool,
    },
    Off {
        off: bool,
    },
    Select {
        id: i32,
    },
    Blackout {
        enabled: bool,
    },
    Pattern {
        enabled: bool,
    },
    Ready {
        ticket: Ticket,
        width: u32,
        height: u32,
        #[serde(default)]
        replaced: bool,
        #[serde(default)]
        hdr: i32,
    },
    Submitted {
        ticket: Ticket,
        dropped: u64,
        pts_us: i64,
        #[serde(default)]
        sample: Sample,
    },
    SurfaceReset {
        ticket: Ticket,
    },
    HdrFailed {
        ticket: Ticket,
    },
    Failed {
        ticket: Ticket,
    },
    GraphicsMemory {
        kib: Option<u64>,
    },
    Playhead {
        ticket: Ticket,
        clock_us: i64,
    },
}
