mod analysis;
mod apply;
mod frames;
mod metadata;
mod motion;
mod path;
mod plan;
mod restore;

use crate::model::Clip;
use analysis::Analysis;
use frames::FrameInput;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Request {
    Plan {
        clip: Box<Clip>,
        media_width: u32,
        media_height: u32,
    },
    Analyse {
        frames: Vec<FrameInput>,
        #[serde(default)]
        motion_tracks: Vec<metadata::MotionTrackInput>,
    },
    Apply {
        clip: Box<Clip>,
        analysis: Analysis,
        output_aspect: f32,
    },
    Remove {
        clip: Box<Clip>,
    },
}

pub fn call(request: Value) -> Result<Value, String> {
    let request: Request = serde_json::from_value(request).map_err(|error| error.to_string())?;
    Ok(match request {
        Request::Plan {
            clip,
            media_width,
            media_height,
        } => json!(plan::plan(&clip, media_width, media_height)?),
        Request::Analyse {
            frames,
            motion_tracks,
        } => json!(analysis::analyse(&frames, &motion_tracks)?),
        Request::Apply {
            clip,
            analysis,
            output_aspect,
        } => json!(apply::apply(&clip, &analysis, output_aspect)),
        Request::Remove { clip } => json!(apply::remove(&clip)),
    })
}
