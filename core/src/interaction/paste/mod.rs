mod apply;
mod clipboard;
mod groups;
mod property;

use crate::model::{Clip, Project};
use clipboard::Clipboard;
use groups::AttributeGroup;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashSet;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    AttributeGroups {
        source: Box<Clip>,
    },
    PasteAttributes {
        project: Box<Project>,
        selected_ids: HashSet<String>,
        linked: bool,
        source: Box<Clipboard>,
        groups: Vec<AttributeGroup>,
    },
}

pub fn run(request: Request) -> Value {
    match request {
        Request::AttributeGroups { source } => json!(groups::available(&source)),
        Request::PasteAttributes {
            project,
            selected_ids,
            linked,
            source,
            groups,
        } => json!(apply::paste_attributes(
            &project,
            &selected_ids,
            linked,
            &source,
            &groups
        )),
    }
}
