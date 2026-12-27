use super::event::Event;
use super::identity::FrameId;
use super::measurements::{Measurements, Sample, TrialSummary};
use super::memory::{self, MemoryReport};
use super::{
    FrameRate, HdrTransfer, Master, ModePlan, OutputPath, Picture, SdrViewing, Signal, Viewport,
    effective_viewing, fit, output_path, plan_mode,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Display {
    pub id: i32,
    pub name: String,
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
    MirrorOnly,
    Opening,
    Waiting,
    Active,
    Blackout,
    Failed,
    Unsupported,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot<'a> {
    pub options: &'a [Display],
    pub display: Option<&'a Display>,
    pub ticket: Ticket,
    pub window_generation: u64,
    pub status: Status,
    pub off: bool,
    pub blackout: bool,
    pub pattern: bool,
    pub path: OutputPath,
    pub hdr_request: i32,
    pub hdr_rejected: bool,
    pub first_submission_us: Option<u64>,
    pub submission_skew_us: Option<u64>,
    pub render_p95_us: Option<u64>,
    pub first_submission_trials: Option<TrialSummary>,
    pub size: Option<(u32, u32)>,
    pub viewport: Option<Viewport>,
    pub dropped: Option<u64>,
    pub pts_us: Option<i64>,
    pub show: bool,
    pub reveal: bool,
    pub feed: bool,
    pub viewing: SdrViewing,
    pub requested_viewing: SdrViewing,
    pub matching: bool,
    pub mode: ModePlan,
    pub graphics_kib: Option<u64>,
    pub audio_drift_us: Option<i64>,
    pub audio_drift_worst_us: Option<u64>,
    pub identity: Option<FrameId>,
    pub memory: Option<MemoryReport>,
}

pub struct Monitor {
    active: bool,
    off: bool,
    blackout: bool,
    pattern: bool,
    mirror: bool,
    preferred: Option<i32>,
    options: Vec<Display>,
    display: Option<Display>,
    ticket: Ticket,
    window_generation: u64,
    key: Option<String>,
    picture: Option<Picture>,
    sdr_path: OutputPath,
    master: Master,
    hdr_route: bool,
    hdr_confirmed: bool,
    hdr_rejected: bool,
    measurements: Measurements,
    measured_route: Option<(Display, OutputPath)>,
    size: Option<(u32, u32)>,
    last: Option<(u64, i64)>,
    rejected: Vec<Display>,
    failed: bool,
    viewing: SdrViewing,
    matching: bool,
    rate: Option<FrameRate>,
    gpu_draw: bool,
    graphics_kib: Option<u64>,
    identity: Option<FrameId>,
}

impl Monitor {
    pub fn new(off: bool) -> Self {
        Self {
            active: false,
            off,
            blackout: false,
            pattern: false,
            mirror: false,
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
            gpu_draw: false,
            graphics_kib: None,
            identity: None,
        }
    }

    pub fn apply(&mut self, event: Event) -> Snapshot<'_> {
        match event {
            Event::Discover {
                host,
                active,
                displays,
                another_display_reported,
                connection_changed,
            } => {
                self.discover(
                    host,
                    active,
                    displays,
                    another_display_reported,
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
                gpu_draw,
                identity,
            } => {
                self.sequence_rate(rate, gpu_draw);
                self.identity = identity;
                self.program(key, picture, master, signal, hdr_route);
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
        mirror: bool,
        connection_changed: Option<i32>,
    ) {
        self.active = active;
        self.mirror = mirror;
        self.options = displays
            .into_iter()
            .filter(|display| display.id != host)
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
    ) {
        let path = output_path(master, signal, false, false);
        let before = self.hdr_request();
        let changed = key != self.key || path != self.sdr_path || picture != self.picture;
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
        if changed || before != self.hdr_request() {
            self.refresh_route(before);
            self.select_target(None);
        }
    }

    fn sequence_rate(&mut self, rate: Option<FrameRate>, gpu_draw: bool) {
        if self.rate != rate || self.gpu_draw != gpu_draw {
            self.rate = rate;
            self.gpu_draw = gpu_draw;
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

    fn measured(&self) -> bool {
        self.measured_route == self.measurement_route()
    }

    fn measurement_route(&self) -> Option<(Display, OutputPath)> {
        let mut display = self.display.clone()?;
        display.id = 0;
        Some((display, self.path()))
    }

    fn hdr_request(&self) -> Option<HdrTransfer> {
        let display = self.display.as_ref()?;
        (self.hdr_route && !self.hdr_rejected && !self.pattern)
            .then(|| HdrTransfer::for_display(self.master, &display.hdr_types))
            .flatten()
    }

    fn path(&self) -> OutputPath {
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

    pub fn snapshot(&self) -> Snapshot<'_> {
        let status = self.status();
        let show = self.display.is_some() && !self.failed;
        let feed = show
            && self.size.is_some()
            && !self.blackout
            && (self.pattern || self.path() != OutputPath::Unavailable);
        Snapshot {
            options: &self.options,
            display: self.display.as_ref(),
            ticket: self.ticket,
            window_generation: self.window_generation,
            status,
            off: self.off,
            blackout: self.blackout,
            pattern: self.pattern,
            path: self.path(),
            hdr_request: self.hdr_request().map_or(0, |transfer| transfer as i32),
            hdr_rejected: self.hdr_rejected,
            first_submission_us: self.measurements.first(),
            submission_skew_us: self.measurements.skew(),
            render_p95_us: self.measurements.render_p95(),
            first_submission_trials: self
                .measured()
                .then(|| self.measurements.summary())
                .flatten(),
            size: self.size,
            viewport: self.size.and_then(|(w, h)| fit(self.picture?, w, h)),
            dropped: self.last.map(|(dropped, _)| dropped),
            pts_us: self.last.map(|(_, pts)| pts),
            show,
            reveal: status == Status::Active,
            feed,
            viewing: effective_viewing(self.viewing, self.master, self.path(), self.gpu_draw),
            requested_viewing: self.viewing,
            matching: self.matching,
            mode: self.mode_plan(),
            graphics_kib: self.graphics_kib,
            audio_drift_us: self.measured().then(|| self.measurements.drift()).flatten(),
            audio_drift_worst_us: self
                .measured()
                .then(|| self.measurements.drift_worst())
                .flatten(),
            identity: self.presented_identity(),
            memory: self.output_memory(),
        }
    }

    fn presented_identity(&self) -> Option<FrameId> {
        let base = self.identity?;
        let pts_us = self.last.map_or(0, |(_, pts)| pts);
        Some(base.at(pts_us, self.ticket.surface))
    }

    fn output_memory(&self) -> Option<MemoryReport> {
        memory::output_report(
            self.size,
            self.picture
                .as_ref()
                .map(|picture| (picture.width, picture.height)),
            self.hdr_request().is_some(),
            self.gpu_draw,
        )
    }

    fn mode_plan(&self) -> ModePlan {
        let (active, offered) = match self.display.as_ref() {
            Some(display) => (display.refresh_millihz, display.modes.as_slice()),
            None => (0, &[][..]),
        };
        plan_mode(self.rate, active, offered, self.matching)
    }

    fn status(&self) -> Status {
        match () {
            () if self.off => Status::Off,
            () if !self.active || self.key.is_none() => Status::Suspended,
            () if self.display.is_none() && self.mirror => Status::MirrorOnly,
            () if self.display.is_none() => Status::NoDisplay,
            () if self.failed => Status::Failed,
            () if self.size.is_none() => Status::Opening,
            () if self.blackout => Status::Blackout,
            () if !self.pattern && self.path() == OutputPath::Unavailable => Status::Unsupported,
            () if self.last.is_some() => Status::Active,
            () => Status::Waiting,
        }
    }
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
