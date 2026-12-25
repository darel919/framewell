use crate::model::{Clip, Us};
use crate::playback::mix;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    Attenuation {
        clip_gain_db: f32,
        track_gain_db: f32,
    },
    DriftToleranceUs {
        fps_num: u32,
        fps_den: u32,
    },
    NeedsRealign {
        position_us: Us,
        master_us: Us,
        tolerance_us: Us,
    },
    PlaybackRate {
        clip: Box<Clip>,
    },
}

pub fn call(request: Request) -> Result<Value, String> {
    Ok(match request {
        Request::Attenuation {
            clip_gain_db,
            track_gain_db,
        } => json!(mix::attenuation(clip_gain_db, track_gain_db)),
        Request::DriftToleranceUs { fps_num, fps_den } => {
            json!(mix::drift_tolerance_us(fps_num, fps_den))
        }
        Request::NeedsRealign {
            position_us,
            master_us,
            tolerance_us,
        } => json!(mix::needs_realign(position_us, master_us, tolerance_us)),
        Request::PlaybackRate { clip } => json!(mix::playback_rate(&clip)),
    })
}
