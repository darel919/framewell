use crate::export::digest;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum Request {
    Sha256Text { text: String },
    Sha256File { path: String },
}

pub fn call(request: Request) -> Result<Value, String> {
    Ok(match request {
        Request::Sha256Text { text } => json!(digest::of_text(&text)),
        Request::Sha256File { path } => json!(digest::of_file(&path)?),
    })
}
