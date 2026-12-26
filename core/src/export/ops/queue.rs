use crate::export::queue::{self, Draft};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    QueueAdmit {
        busy: bool,
        draft: Draft,
    },
    QueueCancel {
        has_job: bool,
        unpublished_output: bool,
    },
    QueueResume {
        failed: bool,
        software: bool,
        software_requested: bool,
    },
}

pub fn call(request: Request) -> Result<Value, String> {
    Ok(match request {
        Request::QueueAdmit { busy, draft } => json!(queue::admit(busy, &draft)),
        Request::QueueCancel {
            has_job,
            unpublished_output,
        } => json!(queue::cancel(has_job, unpublished_output)),
        Request::QueueResume {
            failed,
            software,
            software_requested,
        } => json!(queue::resume(failed, software, software_requested)),
    })
}
