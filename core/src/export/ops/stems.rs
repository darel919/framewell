use crate::export::stems;
use crate::model::Project;
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    #[serde(rename = "stemPlan")]
    Plan { path: PathBuf, sequence_id: String },
    #[serde(rename = "stemView")]
    View {
        path: PathBuf,
        sequence_id: String,
        track_id: String,
    },
}

pub fn call(request: Request) -> Result<Value, String> {
    Ok(match request {
        Request::Plan { path, sequence_id } => {
            json!(stems::stems(&load(&path)?, &sequence_id)?)
        }
        Request::View {
            path,
            sequence_id,
            track_id,
        } => json!(stems::view(&load(&path)?, &sequence_id, &track_id)?),
    })
}

fn load(path: &Path) -> Result<Project, String> {
    crate::store::load_snapshot(path).map_err(|error| error.to_string())
}
