use crate::export::{digest, image_sequence};
use crate::model::Project;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    #[serde(rename = "imageQuote")]
    Quote {
        project: Box<Project>,
        options: image_sequence::Options,
    },
    #[serde(rename = "imageDestination")]
    Destination { tree_id: String },
    #[serde(rename = "imageReleaseHold")]
    ReleaseHold { test_build: bool },
    #[serde(rename = "imageWorkspace")]
    Workspace {
        busy: bool,
        job_id: String,
        snapshot_sha256: String,
    },
}

pub(super) fn call(request: Request) -> Result<Value, String> {
    match request {
        Request::Quote { project, options } => {
            let plan = image_sequence::plan(&project, &options)?;
            image_sequence::contributors(&project, &plan, options.depth)?;
            Ok(json!(plan.quote()))
        }
        Request::ReleaseHold { test_build } => Ok(json!(image_sequence::release_held(test_build))),
        Request::Destination { tree_id } => Ok(json!(image_sequence::destination_path(&tree_id)?)),
        Request::Workspace {
            busy,
            job_id,
            snapshot_sha256,
        } => {
            if busy {
                return Err("An export is already pending.".into());
            }
            if snapshot_sha256.len() != 64
                || !snapshot_sha256.bytes().all(|byte| byte.is_ascii_hexdigit())
            {
                return Err("The project snapshot digest is invalid.".into());
            }
            Ok(json!(digest::of_text(&format!(
                "png:{job_id}:{snapshot_sha256}"
            ))))
        }
    }
}
