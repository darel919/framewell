pub mod autocorrect;
pub mod difference;
pub mod gamut;
pub mod hdr;
pub mod headroom;
pub mod input;
pub mod log2;
pub mod lut;
pub mod master;
pub mod rec709;
pub mod reference;
pub mod source;
pub mod still;
pub(crate) mod transfer_constants;

use crate::model::{AutoCorrection, ColourSignal, LutColourSpace, LutKind, SourceProfile};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Request {
    ScaleCorrection {
        correction: AutoCorrection,
        strength: f32,
    },
    InputTransform {
        profile: SourceProfile,
    },
    AutoColorSupport {
        signal: Option<ColourSignal>,
    },
    InspectLut {
        text: String,
        #[serde(default)]
        space: LutColourSpace,
        #[serde(default)]
        stage: LutKind,
    },
    LutAtlas {
        text: String,
        limit: Option<usize>,
    },
}

pub fn call(request: Value) -> Result<Value, String> {
    let request: Request = serde_json::from_value(request).map_err(|e| e.to_string())?;
    Ok(match request {
        Request::ScaleCorrection {
            correction,
            strength,
        } => json!(autocorrect::scaled(correction, strength)),
        Request::InputTransform { profile } => json!(input::shader_transform(profile)),
        Request::AutoColorSupport { signal } => json!(autocorrect::analysis_support(signal)),
        Request::InspectLut { text, space, stage } => lut::inspect(&text, space, stage)?,
        Request::LutAtlas { text, limit } => lut::atlas_for_limit(&text, limit)?,
    })
}
