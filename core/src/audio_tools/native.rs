use super::envelope::Envelope;
use super::{sampling, silence, sync_by_sound};
use crate::model::{Clip, Us};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SyncRequest {
    reference: Envelope,
    target: Envelope,
    max_lag_us: Us,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SilenceRequest {
    envelope: Envelope,
    settings: silence::SilenceSettings,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SampleRequest {
    clip: Clip,
    peaks_origin_us: Us,
    peak_hop_us: Us,
    hop_us: Us,
}

pub fn estimate_sync(
    request: &str,
    reference: Vec<f32>,
    target: Vec<f32>,
) -> Result<Value, String> {
    let request: SyncRequest = parse(request)?;
    let outcome = sync_by_sound::estimate_sync(
        &request.reference.with_values(reference),
        &request.target.with_values(target),
        request.max_lag_us,
    )?;
    Ok(json!(outcome))
}

pub fn detect_silences(request: &str, values: Vec<f32>) -> Result<Value, String> {
    let request: SilenceRequest = parse(request)?;
    let envelope = request.envelope.with_values(values);
    Ok(json!(silence::detect_silences(
        &envelope,
        &request.settings
    )))
}

pub fn sample_envelope(request: &str, peaks: &[f32]) -> Result<Vec<f32>, String> {
    let request: SampleRequest = parse(request)?;
    Ok(sampling::sample_envelope(
        &request.clip,
        peaks,
        request.peaks_origin_us,
        request.peak_hop_us,
        request.hop_us,
    ))
}

fn parse<T: DeserializeOwned>(text: &str) -> Result<T, String> {
    serde_json::from_str(text).map_err(|error| error.to_string())
}
