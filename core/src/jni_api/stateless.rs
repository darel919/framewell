use crate::archive;
use crate::audio::ducking_gain;
use crate::base64;
use crate::model::{Ducking, Keyframe};
use crate::pressure::{PressureInput, PressureMonitor};
use crate::render::grain::{self, GrainAtlas};
use crate::render::{Texels, curve_lut, curve_texels, keyframe_value, lut_texels, parse_cube};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::{LazyLock, Mutex, PoisonError};

static PRESSURE: LazyLock<Mutex<PressureMonitor>> = LazyLock::new(Mutex::default);

#[derive(Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum Call {
    Keyframe {
        keys: Vec<Keyframe>,
        time_us: i64,
        default: f32,
    },
    KeyframeSeries {
        keys: Vec<Keyframe>,
        start_us: i64,
        step_us: i64,
        count: u32,
        default: f32,
    },
    ParseCube {
        text: String,
    },
    Curve {
        points: Vec<[f32; 2]>,
    },
    CurveTexels {
        points: Vec<[f32; 2]>,
    },
    CubeTexels {
        text: String,
    },
    Ducking {
        source_db: Vec<f32>,
        window_ms: u32,
        ducking: Ducking,
    },
    Pressure {
        input: PressureInput,
    },
    GrainAtlas,
    Archive(archive::Request),
    Color(Value),
    AudioTools(Value),
    Export(Value),
    Device(Value),
    Reference(Value),
    Media(Value),
    Diagnostics(Value),
    Playback(Value),
    Render(Value),
    Interaction(Value),
    Interpretation(Value),
    Stabilise(Value),
    Speech(Value),
    Matting(Value),
}

pub fn call(request: &str) -> Result<Value, String> {
    Ok(
        match serde_json::from_str(request).map_err(|e| e.to_string())? {
            Call::Keyframe {
                keys,
                time_us,
                default,
            } => json!(keyframe_value(&keys, time_us, default)),
            Call::KeyframeSeries {
                keys,
                start_us,
                step_us,
                count,
                default,
            } => json!(
                (0..i64::from(count))
                    .map(|index| keyframe_value(&keys, start_us + index * step_us, default))
                    .collect::<Vec<_>>()
            ),
            Call::ParseCube { text } => {
                let lut = parse_cube(&text).map_err(|e| e.to_string())?;
                json!({ "size": lut.size, "rgb": lut.rgb })
            }
            Call::Curve { points } => json!(curve_lut(&points).to_vec()),
            Call::CurveTexels { points } => texels_json(&curve_texels(&curve_lut(&points))),
            Call::CubeTexels { text } => {
                let lut = parse_cube(&text).map_err(|e| e.to_string())?;
                texels_json(&lut_texels(&lut))
            }
            Call::Ducking {
                source_db,
                window_ms,
                ducking,
            } => json!(ducking_gain(&source_db, window_ms, &ducking)),
            Call::Pressure { input } => {
                let mut monitor = PRESSURE.lock().unwrap_or_else(PoisonError::into_inner);
                json!(monitor.update(input))
            }
            Call::Archive(request) => archive::call(request)?,
            Call::Color(request) => crate::color::call(request)?,
            Call::AudioTools(request) => crate::audio_tools::call(request)?,
            Call::Export(request) => crate::export::call(request)?,
            Call::Device(request) => crate::device::call(request)?,
            Call::Reference(request) => crate::reference::call(request)?,
            Call::Media(request) => crate::media::call(request)?,
            Call::Diagnostics(request) => crate::diagnostics::call(request)?,
            Call::Playback(request) => crate::playback::call(request)?,
            Call::Render(request) => crate::render::requests::call(request)?,
            Call::Interpretation(request) => crate::interpretation::call(request)?,
            Call::Interaction(request) => crate::interaction::call(request)?,
            Call::Stabilise(request) => crate::stabilise::call(request)?,
            Call::Speech(request) => crate::speech::call(request)?,
            Call::Matting(request) => crate::matting::call(request)?,
            Call::GrainAtlas => {
                let atlas = GrainAtlas::generate();
                json!({
                    "tile": grain::TILE,
                    "levels": grain::LEVELS,
                    "channels": grain::CHANNELS,
                    "data": base64::encode(atlas.bytes()),
                })
            }
        },
    )
}

fn texels_json(texels: &Texels) -> Value {
    json!({
        "width": texels.width,
        "height": texels.height,
        "rgba8": base64::encode(&texels.rgba8),
        "rgba16f": base64::encode(&texels.rgba16f),
    })
}
