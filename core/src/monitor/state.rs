use super::{Master, OutputPath, Picture, Signal, Viewport, fit, output_path};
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
        another_display_reported: bool,
        connection_changed: Option<i32>,
    },
    Program {
        key: Option<String>,
        picture: Option<Picture>,
        master: Master,
        signal: Signal,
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
    },
    Submitted {
        ticket: Ticket,
        dropped: u64,
        pts_us: i64,
    },
    Failed {
        ticket: Ticket,
    },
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
    pub size: Option<(u32, u32)>,
    pub viewport: Option<Viewport>,
    pub dropped: Option<u64>,
    pub pts_us: Option<i64>,
    pub show: bool,
    pub reveal: bool,
    pub feed: bool,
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
    path: OutputPath,
    size: Option<(u32, u32)>,
    last: Option<(u64, i64)>,
    rejected: Vec<Display>,
    failed: bool,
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
            path: OutputPath::Unavailable,
            size: None,
            last: None,
            rejected: Vec::new(),
            failed: false,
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
            } => self.program(key, picture, master, signal),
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
                self.blackout = enabled;
                self.invalidate_frames();
            }
            Event::Pattern { enabled } if self.pattern != enabled => {
                self.pattern = enabled;
                self.invalidate_frames();
            }
            Event::Ready {
                ticket,
                width,
                height,
                replaced,
            } if ticket == self.ticket && width > 0 && height > 0 => {
                if replaced || self.size.is_some_and(|size| size != (width, height)) {
                    self.invalidate_frames();
                }
                self.size = Some((width, height));
            }
            Event::Submitted {
                ticket,
                dropped,
                pts_us,
            } if ticket == self.ticket && self.snapshot().feed => {
                self.last = Some((dropped, pts_us));
            }
            Event::Failed { ticket } if ticket == self.ticket && !self.failed => {
                self.reject_current();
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
    ) {
        let path = output_path(master, signal, false, false);
        if key != self.key || path != self.path || picture != self.picture {
            if key != self.key {
                self.ticket.project = self.ticket.project.wrapping_add(1);
            }
            self.key = key;
            self.picture = picture;
            self.path = path;
            self.invalidate_frames();
            self.select_target(None);
        }
    }

    fn invalidate_window(&mut self) {
        self.window_generation = self.window_generation.wrapping_add(1);
        self.size = None;
        self.failed = false;
        self.invalidate_frames();
    }

    fn invalidate_frames(&mut self) {
        self.ticket.surface = self.ticket.surface.wrapping_add(1);
        self.last = None;
    }

    pub fn snapshot(&self) -> Snapshot<'_> {
        let status = self.status();
        let show = self.display.is_some() && !self.failed;
        let feed = show
            && self.size.is_some()
            && !self.blackout
            && (self.pattern || self.path != OutputPath::Unavailable);
        Snapshot {
            options: &self.options,
            display: self.display.as_ref(),
            ticket: self.ticket,
            window_generation: self.window_generation,
            status,
            off: self.off,
            blackout: self.blackout,
            pattern: self.pattern,
            path: self.path,
            size: self.size,
            viewport: self.size.and_then(|(w, h)| fit(self.picture?, w, h)),
            dropped: self.last.map(|(dropped, _)| dropped),
            pts_us: self.last.map(|(_, pts)| pts),
            show,
            reveal: status == Status::Active,
            feed,
        }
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
            () if !self.pattern && self.path == OutputPath::Unavailable => Status::Unsupported,
            () if self.last.is_some() => Status::Active,
            () => Status::Waiting,
        }
    }
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
