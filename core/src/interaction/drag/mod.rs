mod frames;
mod session;
mod slide;

use crate::edit::{Edge, TimelineEdit, TrimMode};
use crate::model::{Clip, Project, Us};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use session::Session;
use std::sync::{Mutex, MutexGuard, PoisonError};

const MIN_CLIP_US: Us = 10_000;

static SESSION: Mutex<Option<Session>> = Mutex::new(None);

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub enum Tool {
    Select,
    Ripple,
    Roll,
    Slip,
    Slide,
}

impl Tool {
    fn trim_mode(self) -> TrimMode {
        match self {
            Self::Ripple => TrimMode::Ripple,
            Self::Roll => TrimMode::Roll,
            Self::Select | Self::Slip | Self::Slide => TrimMode::Normal,
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub enum Grab {
    Body,
    TrimStart,
    TrimEnd,
}

impl Grab {
    fn trim_edge(self) -> Option<Edge> {
        match self {
            Self::Body => None,
            Self::TrimStart => Some(Edge::Start),
            Self::TrimEnd => Some(Edge::End),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Begin {
    project: Project,
    clip_id: String,
    grab: Grab,
    tool: Tool,
    selected_ids: Vec<String>,
    linked: bool,
    playhead_us: Us,
    snapping: bool,
    threshold_us: Us,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Frame {
    clip_id: String,
    track_id: String,
    start_us: Us,
    duration_us: Us,
    source_in_us: Us,
}

impl Frame {
    fn of(clip: &Clip, track_id: &str) -> Self {
        Self {
            clip_id: clip.id.clone(),
            track_id: track_id.to_string(),
            start_us: clip.start_us,
            duration_us: clip.duration_us,
            source_in_us: clip.source_in_us,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    group: Vec<String>,
    frames: Vec<Frame>,
    snap_locked: bool,
}

pub fn begin(begin: Begin) -> Option<Preview> {
    let mut slot = lock();
    *slot = Session::start(begin);
    slot.as_ref().map(Session::preview)
}

pub fn update(delta_us: Us, hovered_track_id: Option<&str>) -> Option<Preview> {
    let mut slot = lock();
    let session = slot.as_mut()?;
    session.update(delta_us, hovered_track_id);
    Some(session.preview())
}

pub fn finish(project: &Project) -> Vec<TimelineEdit> {
    lock()
        .take()
        .map_or_else(Vec::new, |session| session.commands(project))
}

pub fn cancel() {
    *lock() = None;
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    #[serde(rename = "beginDrag")]
    Begin(Box<Begin>),
    #[serde(rename = "updateDrag")]
    Update {
        delta_us: Us,
        hovered_track_id: Option<String>,
    },
    #[serde(rename = "finishDrag")]
    Finish { project: Box<Project> },
    #[serde(rename = "cancelDrag")]
    Cancel,
}

pub fn run(request: Request) -> Value {
    match request {
        Request::Begin(begin_request) => json!(begin(*begin_request)),
        Request::Update {
            delta_us,
            hovered_track_id,
        } => json!(update(delta_us, hovered_track_id.as_deref())),
        Request::Finish { project } => json!(finish(&project)),
        Request::Cancel => {
            cancel();
            Value::Null
        }
    }
}

fn lock() -> MutexGuard<'static, Option<Session>> {
    SESSION.lock().unwrap_or_else(PoisonError::into_inner)
}
