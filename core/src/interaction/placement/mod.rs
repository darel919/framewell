mod insert;
mod new_clip;
mod size;
mod source;

use crate::model::{ClipKind, Generator, Project, TrackKind, Us};
use insert::{InsertRequest, plan_insert};
use new_clip::new_clip;
use serde::Deserialize;
use serde_json::{Value, json};

pub use source::{SourceRequest, plan_source};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    SourcePlacement(Box<SourceRequest>),
    InsertIntoTimeline(Box<InsertRequest>),
    NewClip {
        kind: ClipKind,
        name: String,
        start_us: Us,
        generator: Option<Generator>,
    },
    NextTrackNumber {
        project: Box<Project>,
        kind: TrackKind,
    },
}

pub fn run(request: Request) -> Value {
    match request {
        Request::SourcePlacement(request) => json!(plan_source(*request)),
        Request::InsertIntoTimeline(request) => json!(plan_insert(*request)),
        Request::NewClip {
            kind,
            name,
            start_us,
            generator,
        } => json!(new_clip(kind, name, start_us, generator)),
        Request::NextTrackNumber { project, kind } => {
            json!(source::next_track_number(&project, kind))
        }
    }
}
