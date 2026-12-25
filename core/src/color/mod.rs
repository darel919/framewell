pub mod autocorrect;
pub mod gamut;
pub mod input;
pub mod log2;
pub mod rec709;
pub mod source;

use crate::model::AutoCorrection;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Request {
    ScaleCorrection {
        correction: AutoCorrection,
        strength: f32,
    },
}

pub fn call(request: Value) -> Result<Value, String> {
    let request: Request = serde_json::from_value(request).map_err(|e| e.to_string())?;
    Ok(match request {
        Request::ScaleCorrection {
            correction,
            strength,
        } => json!(autocorrect::scaled(correction, strength)),
    })
}
