use crate::export::batch::{Batch, NewJob, Outcome};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    #[serde(rename = "batchAdd")]
    Add { queue: String, job: Box<NewJob> },
    #[serde(rename = "batchNext")]
    Next { queue: String },
    #[serde(rename = "batchFinish")]
    Finish {
        queue: String,
        id: String,
        outcome: Outcome,
        reason: Option<String>,
    },
    #[serde(rename = "batchRetry")]
    Retry { queue: String, id: String },
    #[serde(rename = "batchRemove")]
    Remove {
        queue: String,
        id: Option<String>,
        #[serde(default)]
        include_running: bool,
    },
    #[serde(rename = "batchRecover")]
    Recover { queue: String },
}

pub fn call(request: Request) -> Result<Value, String> {
    Ok(match request {
        Request::Add { queue, job } => {
            let mut batch = Batch::parse(&queue)?;
            let refusal = batch.add(*job)?;
            let queue = if refusal.is_none() {
                batch.encode()?
            } else {
                queue
            };
            json!({ "queue": queue, "refusal": refusal })
        }
        Request::Next { queue } => {
            let mut batch = Batch::parse(&queue)?;
            let job = batch.next();
            json!({ "queue": batch.encode()?, "job": job })
        }
        Request::Finish {
            queue,
            id,
            outcome,
            reason,
        } => {
            let mut batch = Batch::parse(&queue)?;
            let discards_output = batch.finish(&id, outcome, reason);
            json!({ "queue": batch.encode()?, "discardsOutput": discards_output })
        }
        Request::Retry { queue, id } => {
            let mut batch = Batch::parse(&queue)?;
            batch.retry(&id)?;
            json!({ "queue": batch.encode()? })
        }
        Request::Remove {
            queue,
            id,
            include_running,
        } => {
            let mut batch = Batch::parse(&queue)?;
            let removed = batch.remove(id.as_deref(), include_running)?;
            json!({ "queue": batch.encode()?, "removed": removed })
        }
        Request::Recover { queue } => {
            let mut batch = Batch::parse(&queue)?;
            let interrupted = batch.recover();
            json!({ "queue": batch.encode()?, "interrupted": interrupted })
        }
    })
}
