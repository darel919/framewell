use super::event::Event;
use super::identity::{FrameId, IdentityCache};
use super::measurements::{Measurements, Sample};
use super::snapshot::Snapshot;
use super::{
    FrameRate, HdrTransfer, Master, MonitorSource, OutputPath, Picture, SdrViewing, Signal,
    output_path,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Display {
    pub id: i32,
    pub name: String,
    pub valid: bool,
    pub presentation: bool,
    pub width: u32,
    pub height: u32,
    pub refresh_millihz: u32,
    pub rotation: i32,
    pub hdr_types: Vec<i32>,
    #[serde(default)]
    pub modes: Vec<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ticket {
    pub project: u64,
    pub surface: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Off,
    Suspended,
    NoDisplay,
    NoPresentation,
    Opening,
    Waiting,
    Active,
    Blackout,
    Failed,
    Unsupported,
}

pub struct Monitor {
    pub(super) active: bool,
    pub(super) off: bool,
    pub(super) blackout: bool,
    pub(super) pattern: bool,
    pub(super) external_display_reported: bool,
    preferred: Option<i32>,
    pub(super) options: Vec<Display>,
    pub(super) display: Option<Display>,
    pub(super) ticket: Ticket,
    pub(super) window_generation: u64,
    pub(super) key: Option<String>,
    pub(super) picture: Option<Picture>,
    sdr_path: OutputPath,
    pub(super) master: Master,
    hdr_route: bool,
    hdr_confirmed: bool,
    pub(super) hdr_rejected: bool,
    pub(super) measurements: Measurements,
    measured_route: Option<(Display, OutputPath)>,
    pub(super) size: Option<(u32, u32)>,
    pub(super) last: Option<(u64, i64)>,
    rejected: Vec<Display>,
    pub(super) failed: bool,
    pub(super) viewing: SdrViewing,
    pub(super) matching: bool,
    pub(super) rate: Option<FrameRate>,
    pub(super) source: MonitorSource,
    pub(super) graphics_kib: Option<u64>,
    pub(super) identity: Option<FrameId>,
    pub(super) identity_cache: IdentityCache,
}

impl Monitor {
    pub fn new(off: bool) -> Self {
        Self {
            active: false,
            off,
            blackout: false,
            pattern: false,
            external_display_reported: false,
            preferred: None,
            options: Vec::new(),
            display: None,
            ticket: Ticket {
                project: 0,
                surface: 0,
            },
            window_generation: 0,
            key: None,
            picture: None,
            sdr_path: OutputPath::Unavailable,
            master: Master::Sdr,
            hdr_route: false,
            hdr_confirmed: false,
            hdr_rejected: false,
            measurements: Measurements::default(),
            measured_route: None,
            size: None,
            last: None,
            rejected: Vec::new(),
            failed: false,
            viewing: SdrViewing::Reference,
            matching: false,
            rate: None,
            source: MonitorSource::None,
            graphics_kib: None,
            identity: None,
            identity_cache: IdentityCache::default(),
        }
    }

    pub fn apply(&mut self, event: Event) -> Snapshot<'_> {
        match event {
            Event::Discover {
                host,
                active,
                displays,
                reported_displays,
                connection_changed,
            } => {
                self.discover(
                    host,
                    active,
                    displays,
                    reported_displays,
                    connection_changed,
                );
            }
            Event::Program {
                key,
                picture,
                master,
                signal,
                hdr_route,
                rate,
                source,
                identity,
            } => {
                self.sequence_rate(rate);
                self.identity = identity;
                self.program(key, picture, master, signal, hdr_route, source);
            }
            Event::Viewing { viewing } if self.viewing != viewing => {
                self.viewing = viewing;
                self.invalidate_frames();
            }
            Event::Matching { enabled } => self.matching = enabled,
            Event::Off { off } if self.off != off => {
                self.off = off;
                self.rejected.clear();
                self.select_target(None);
            }
            Event::Select { id } if self.options.iter().any(|d| d.id == id) => {
                self.preferred = Some(id);
                self.rejected.retain(|display| display.id != id);
                if self.failed
                    && self
                        .display
                        .as_ref()
                        .is_some_and(|display| display.id == id)
                {
                    self.invalidate_window();
                }
                self.select_target(Some(id));
            }
            Event::Blackout { enabled } if self.blackout != enabled => {
                let before = self.hdr_request();
                self.blackout = enabled;
                self.refresh_route(before);
            }
            Event::Pattern { enabled } if self.pattern != enabled => {
                let before = self.hdr_request();
                self.pattern = enabled;
                self.refresh_route(before);
            }
            Event::Ready {
                ticket,
                width,
                height,
                replaced,
                hdr,
            } if ticket == self.ticket && width > 0 && height > 0 => {
                self.ready(width, height, replaced, hdr);
            }
            Event::Submitted {
                ticket,
                dropped,
                pts_us,
                sample,
            } if ticket == self.ticket && self.snapshot().feed => {
                if !self.pattern {
                    self.record(sample);
                }
                self.last = Some((dropped, pts_us));
            }
            Event::SurfaceReset { ticket } if ticket == self.ticket => self.invalidate_window(),
            Event::HdrFailed { ticket }
                if ticket == self.ticket && self.hdr_request().is_some() =>
            {
                self.hdr_rejected = true;
                self.invalidate_window();
            }
            Event::Failed { ticket } if ticket == self.ticket && !self.failed => {
                self.reject_current();
            }
            Event::GraphicsMemory { kib } => self.graphics_kib = kib,
            Event::Playhead { ticket, clock_us } if ticket == self.ticket => {
                self.playhead(clock_us);
            }
            _ => {}
        }
        self.snapshot()
    }

    fn discover(
        &mut self,
        host: i32,
        active: bool,
        displays: Vec<Display>,
        reported_displays: Vec<Display>,
        connection_changed: Option<i32>,
    ) {
        self.active = active;
        self.external_display_reported = reported_displays
            .iter()
            .any(|display| display.valid && display.id != host);
        self.options = displays
            .into_iter()
            .filter(|display| display.id != host && display.valid && display.presentation)
            .collect();
        self.rejected.retain(|display| {
            active && self.options.contains(display) && Some(display.id) != connection_changed
        });
        if let Some(id) = connection_changed {
            if self.preferred == Some(id) {
                self.preferred = None;
            }
            if self
                .display
                .as_ref()
                .is_some_and(|display| display.id == id)
            {
                self.display = None;
                self.hdr_rejected = false;
                self.invalidate_window();
            }
        }
        if self
            .preferred
            .is_some_and(|id| !self.options.iter().any(|d| d.id == id))
        {
            self.preferred = None;
        }
        self.select_target(None);
    }

    fn select_target(&mut self, explicit: Option<i32>) {
        let eligible = || {
            self.options
                .iter()
                .filter(|display| !self.rejected.contains(display))
        };
        let find = |id| eligible().find(|display| display.id == id);
        let next = (self.active && !self.off && self.key.is_some())
            .then(|| {
                explicit
                    .and_then(find)
                    .or_else(|| self.display.as_ref().and_then(|d| find(d.id)))
                    .or_else(|| self.preferred.and_then(find))
                    .or_else(|| eligible().next())
                    .or_else(|| {
                        self.display
                            .as_ref()
                            .filter(|display| self.rejected.contains(display))
                    })
            })
            .flatten()
            .cloned();
        if next != self.display {
            self.display = next;
            self.hdr_rejected = false;
            self.invalidate_window();
        }
    }

    fn reject_current(&mut self) {
        if let Some(display) = self.display.clone() {
            self.rejected.push(display);
        }
        self.invalidate_window();
        self.failed = true;
        self.select_target(None);
    }

    fn program(
        &mut self,
        key: Option<String>,
        picture: Option<Picture>,
        master: Master,
        signal: Signal,
        hdr_route: bool,
        source: MonitorSource,
    ) {
        let path = output_path(master, signal, false, false);
        let before = self.hdr_request();
        let changed = key != self.key
            || path != self.sdr_path
            || picture != self.picture
            || source != self.source;
        if key != self.key {
            self.ticket.project = self.ticket.project.wrapping_add(1);
        }
        if self.master != master || self.hdr_route != hdr_route {
            self.hdr_rejected = false;
        }
        self.key = key;
        self.picture = picture;
        self.master = master;
        self.sdr_path = path;
        self.hdr_route = hdr_route;
        self.source = source;
        if changed || before != self.hdr_request() {
            self.refresh_route(before);
            self.select_target(None);
        }
    }

    fn sequence_rate(&mut self, rate: Option<FrameRate>) {
        if self.rate != rate {
            self.rate = rate;
            self.invalidate_frames();
        }
    }

    fn record(&mut self, sample: Sample) {
        self.reset_measurements_on_route_change();
        let first = self.last.is_none() && sample.ready_us.is_some();
        self.measurements.record(sample, first);
    }

    fn playhead(&mut self, clock_us: i64) {
        let Some((_, pts_us)) = self.last else {
            return;
        };
        if self.pattern {
            return;
        }
        self.reset_measurements_on_route_change();
        self.measurements.record_playhead(pts_us, clock_us);
    }

    fn reset_measurements_on_route_change(&mut self) {
        let route = self.measurement_route();
        if self.measured_route != route {
            self.measured_route = route;
            self.measurements = Measurements::default();
        }
    }

    pub(super) fn measured(&self) -> bool {
        self.measured_route == self.measurement_route()
    }

    fn measurement_route(&self) -> Option<(Display, OutputPath)> {
        let mut display = self.display.clone()?;
        display.id = 0;
        Some((display, self.path()))
    }

    pub(super) fn hdr_request(&self) -> Option<HdrTransfer> {
        let display = self.display.as_ref()?;
        (self.hdr_route && !self.hdr_rejected && !self.pattern)
            .then(|| HdrTransfer::for_display(self.master, &display.hdr_types))
            .flatten()
    }

    pub(super) fn path(&self) -> OutputPath {
        match self.hdr_request() {
            Some(transfer) if self.hdr_confirmed => transfer.path(self.master),
            Some(_) => OutputPath::Unavailable,
            None => self.sdr_path,
        }
    }

    fn ready(&mut self, width: u32, height: u32, replaced: bool, hdr: i32) {
        if self.hdr_request().map_or(0, |transfer| transfer as i32) != hdr {
            return;
        }
        if replaced || self.size.is_some_and(|size| size != (width, height)) {
            self.invalidate_frames();
        }
        self.size = Some((width, height));
        self.hdr_confirmed = hdr != 0;
    }

    fn refresh_route(&mut self, before: Option<HdrTransfer>) {
        if before != self.hdr_request() {
            self.invalidate_window();
        } else {
            self.invalidate_frames();
        }
    }

    fn invalidate_window(&mut self) {
        self.window_generation = self.window_generation.wrapping_add(1);
        self.size = None;
        self.hdr_confirmed = false;
        self.failed = false;
        self.invalidate_frames();
    }

    fn invalidate_frames(&mut self) {
        self.ticket.surface = self.ticket.surface.wrapping_add(1);
        self.last = None;
        self.measurements.invalidate_frame();
    }
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
