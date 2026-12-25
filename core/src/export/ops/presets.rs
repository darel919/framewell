use crate::export::geometry::Size;
use crate::export::presets::{self, custom};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    PresetCatalog {
        source_width: i64,
        source_height: i64,
    },
    PresetResolve {
        id: String,
    },
    CustomCheck {
        text: String,
        source_width: i64,
        source_height: i64,
        encoder_accepts: Option<bool>,
    },
}

pub fn call(request: Request) -> Result<Value, String> {
    Ok(match request {
        Request::PresetCatalog {
            source_width,
            source_height,
        } => json!(presets::catalog(size(source_width, source_height))),
        Request::PresetResolve { id } => json!(presets::resolve(&id)),
        Request::CustomCheck {
            text,
            source_width,
            source_height,
            encoder_accepts,
        } => json!(custom::check(
            &text,
            size(source_width, source_height),
            encoder_accepts
        )),
    })
}

fn size(width: i64, height: i64) -> Size {
    Size { width, height }
}
