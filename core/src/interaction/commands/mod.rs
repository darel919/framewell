mod clip;
mod markers;
mod range;
mod ripple;
mod targeted;

use crate::edit::Edge;
use crate::model::{Project, Us};
use range::RangePlan;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashSet;

pub use clip::{move_clips, slip_clips, trim_clips};
pub use range::plan as plan_range;
pub use ripple::delete as ripple_delete;
pub use targeted::{
    delete_selection, link_selection, split_at_playhead, trim_at_playhead, unlink_selection,
};

#[derive(Debug, Clone, Copy)]
pub struct Span {
    pub start_us: Us,
    pub end_us: Us,
}

impl Span {
    fn duration_us(self) -> Us {
        self.end_us - self.start_us
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum Request {
    Clip(ClipRequest),
    Targeted(TargetedRequest),
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ClipRequest {
    MoveClips {
        project: Box<Project>,
        clip_ids: Vec<String>,
        primary_id: String,
        delta_us: Us,
        target_track_id: String,
    },
    RippleDelete {
        project: Box<Project>,
        clip_ids: Vec<String>,
    },
    RangeDelete {
        project: Box<Project>,
        start_us: Us,
        end_us: Us,
    },
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum TargetedRequest {
    SplitAtPlayhead {
        project: Box<Project>,
        selected_ids: HashSet<String>,
        linked: bool,
        at_us: Us,
    },
    DeleteSelection {
        project: Box<Project>,
        selected_ids: HashSet<String>,
        linked: bool,
        ripple: bool,
    },
    TrimAtPlayhead {
        project: Box<Project>,
        selected_ids: HashSet<String>,
        linked: bool,
        at_us: Us,
        edge: Edge,
    },
    LinkSelection {
        project: Box<Project>,
        selected_ids: HashSet<String>,
        link_id: String,
    },
    UnlinkSelection {
        project: Box<Project>,
        selected_ids: HashSet<String>,
    },
}

pub fn run(request: Request) -> Value {
    match request {
        Request::Clip(request) => run_clip(request),
        Request::Targeted(request) => run_targeted(request),
    }
}

fn run_clip(request: ClipRequest) -> Value {
    match request {
        ClipRequest::MoveClips {
            project,
            clip_ids,
            primary_id,
            delta_us,
            target_track_id,
        } => json!(move_clips(
            &project,
            &clip_ids,
            &primary_id,
            delta_us,
            &target_track_id
        )),
        ClipRequest::RippleDelete { project, clip_ids } => {
            json!(ripple_delete(&project, &clip_ids))
        }
        ClipRequest::RangeDelete {
            project,
            start_us,
            end_us,
        } => range_value(plan_range(&project, Span { start_us, end_us })),
    }
}

fn run_targeted(request: TargetedRequest) -> Value {
    match request {
        TargetedRequest::SplitAtPlayhead {
            project,
            selected_ids,
            linked,
            at_us,
        } => json!(split_at_playhead(&project, &selected_ids, linked, at_us)),
        TargetedRequest::DeleteSelection {
            project,
            selected_ids,
            linked,
            ripple,
        } => json!(delete_selection(&project, &selected_ids, linked, ripple)),
        TargetedRequest::TrimAtPlayhead {
            project,
            selected_ids,
            linked,
            at_us,
            edge,
        } => json!(trim_at_playhead(
            &project,
            &selected_ids,
            linked,
            at_us,
            edge
        )),
        TargetedRequest::LinkSelection {
            project,
            selected_ids,
            link_id,
        } => json!(link_selection(&project, &selected_ids, &link_id)),
        TargetedRequest::UnlinkSelection {
            project,
            selected_ids,
        } => json!(unlink_selection(&project, &selected_ids)),
    }
}

fn range_value(plan: RangePlan) -> Value {
    match plan {
        RangePlan::Ready(commands) => json!({ "status": "ready", "commands": commands }),
        RangePlan::Refused(reason) => json!({ "status": "refused", "reason": reason }),
    }
}
