use super::RUNS;
use super::model;
use super::run::{ClipSpec, Run, Step};
use crate::base64;
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Request {
    ModelStatus { directory: String },
    VerifyFile { name: String, path: String },
    Open { directory: String, clip: ClipSpec },
    Origin { handle: i64, origin_us: i64 },
    Push { handle: i64, samples: String },
    Window { handle: i64, flush: bool },
    DecodeStart { handle: i64, length: usize },
    DecodeStep { handle: i64, logits: String },
    Close { handle: i64 },
}

pub fn dispatch(request: Value) -> Result<Value, String> {
    let request: Request = serde_json::from_value(request).map_err(|error| error.to_string())?;
    match request {
        Request::ModelStatus { directory } => Ok(json!({
            "model": model::MODEL_NAME,
            "files": model::status(Path::new(&directory)),
        })),
        Request::VerifyFile { name, path } => {
            model::verify_named(&name, Path::new(&path))?;
            Ok(json!({}))
        }
        Request::Open { directory, clip } => {
            let run = Run::open(Path::new(&directory), clip)?;
            Ok(json!({ "handle": RUNS.insert(run) }))
        }
        Request::Origin { handle, origin_us } => with_run(handle, |run| {
            run.set_origin(origin_us);
            Ok(json!({}))
        }),
        Request::Push { handle, samples } => {
            let samples = floats(&base64::decode(&samples)?)?;
            with_run(handle, |run| Ok(json!(run.push(&samples)?)))
        }
        Request::Window { handle, flush } => with_run(handle, |run| {
            Ok(match run.next_window(flush)? {
                Some(mel) => json!({ "ready": true, "mel": base64::encode(&bytes_of(&mel)) }),
                None => json!({ "ready": false }),
            })
        }),
        Request::DecodeStart { handle, length } => {
            with_run(handle, |run| Ok(json!(run.start_decode(length)?)))
        }
        Request::DecodeStep { handle, logits } => {
            let mut logits = floats(&base64::decode(&logits)?)?;
            with_run(handle, |run| {
                Ok(decode_reply(run.step_decode(&mut logits)?))
            })
        }
        Request::Close { handle } => {
            let closed = with_run(handle, |run| Ok(json!(run.closed())))?;
            RUNS.remove(handle);
            Ok(closed)
        }
    }
}

fn with_run(
    handle: i64,
    use_run: impl FnOnce(&mut Run) -> Result<Value, String>,
) -> Result<Value, String> {
    RUNS.with(handle, use_run).and_then(|reply| reply)
}

fn decode_reply(step: Step) -> Value {
    match step {
        Step::Feed(state) => json!({
            "done": false,
            "tokens": state.tokens,
            "position": state.position,
        }),
        Step::Done => json!({ "done": true }),
    }
}

fn floats(bytes: &[u8]) -> Result<Vec<f32>, String> {
    let (chunks, remainder) = bytes.as_chunks::<4>();
    if !remainder.is_empty() {
        return Err("float data must hold whole 32-bit values".to_owned());
    }
    Ok(chunks
        .iter()
        .map(|chunk| f32::from_le_bytes(*chunk))
        .collect())
}

fn bytes_of(values: &[f32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}
