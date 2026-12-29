use crate::export::queue::{self, Draft};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    #[serde(rename = "queueAdmit")]
    Admit { busy: bool, draft: Draft },
    #[serde(rename = "queueCancel")]
    Cancel {
        has_job: bool,
        unpublished_output: bool,
    },
    #[serde(rename = "queueResume")]
    Resume {
        failed: bool,
        software: bool,
        software_requested: bool,
    },
    FolderTempDecision {
        current_name: Option<String>,
        current_size: Option<i64>,
        temp_name: String,
        expected_size: i64,
    },
}

pub fn call(request: Request) -> Result<Value, String> {
    Ok(match request {
        Request::Admit { busy, draft } => json!(queue::admit(busy, &draft)),
        Request::Cancel {
            has_job,
            unpublished_output,
        } => json!(queue::cancel(has_job, unpublished_output)),
        Request::Resume {
            failed,
            software,
            software_requested,
        } => json!(queue::resume(failed, software, software_requested)),
        Request::FolderTempDecision {
            current_name,
            current_size,
            temp_name,
            expected_size,
        } => json!(queue::temp_delete_decision(
            current_name.as_deref(),
            current_size,
            &temp_name,
            expected_size,
        )),
    })
}
