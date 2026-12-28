use super::identity::FrameId;
use super::measurements::TrialSummary;
use super::memory::{self, MemoryReport};
use super::state::{Display, Monitor, Status, Ticket};
use super::{
    ModePlan, MonitorSource, OutputPath, SdrViewing, Viewport, effective_viewing, fit, plan_mode,
};
use serde::Serialize;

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
    pub source: MonitorSource,
}

impl Monitor {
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
            viewing: effective_viewing(
                self.viewing,
                self.master,
                self.path(),
                self.source == MonitorSource::Gpu,
            ),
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
            source: self.source,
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
            self.source == MonitorSource::Gpu,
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
