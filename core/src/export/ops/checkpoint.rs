use crate::export::checkpoint::{self, FileRecord};
use crate::render::fault::Ledger;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    #[serde(rename = "checkpointOpen")]
    Open {
        stored: Option<String>,
        key: String,
        sources: String,
    },
    #[serde(rename = "checkpointHas")]
    Has {
        manifest: String,
        chunk: Option<usize>,
        file: Option<FileRecord>,
    },
    #[serde(rename = "checkpointRecord")]
    Record {
        manifest: String,
        chunk: Option<usize>,
        file: Option<FileRecord>,
    },
    #[serde(rename = "checkpointLedger")]
    Ledger { manifest: String },
    #[serde(rename = "checkpointSetLedger")]
    SetLedger { manifest: String, ledger: Ledger },
    #[serde(rename = "checkpointPublishGate")]
    PublishGate { manifest: String },
}

pub fn call(request: Request) -> Result<Value, String> {
    Ok(match request {
        Request::Open {
            stored,
            key,
            sources,
        } => json!(checkpoint::open(stored.as_deref(), &key, &sources)?),
        Request::Has {
            manifest,
            chunk,
            file,
        } => json!(checkpoint::has(&manifest, chunk, file.as_ref())?),
        Request::Record {
            manifest,
            chunk,
            file,
        } => json!(checkpoint::record(&manifest, chunk, file)?),
        Request::Ledger { manifest } => json!(checkpoint::ledger(&manifest)?),
        Request::SetLedger { manifest, ledger } => {
            json!(checkpoint::set_ledger(&manifest, ledger)?)
        }
        Request::PublishGate { manifest } => json!(checkpoint::publish_gate(&manifest).err()),
    })
}
