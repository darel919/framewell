use super::identity;
use super::report::FileReport;
use super::signal::{Class, Signal, classify};
use crate::model::ColourTags;
use serde::{Deserialize, Serialize};

pub const VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub version: u32,
    pub source_fingerprint: String,
    pub baked: String,
    pub file_bytes: u64,
    pub mime: String,
    pub profile: Option<i32>,
    pub bit_depth: Option<u8>,
    pub width: i32,
    pub height: i32,
    pub duration_us: i64,
    pub signal: Signal,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Query {
    pub probe: Option<Box<FileReport>>,
    pub file_bytes: u64,
    pub fingerprint: String,
    pub source: Option<ColourTags>,
    pub expected_duration_us: Option<i64>,
}

pub fn build(query: &Query) -> Result<Manifest, String> {
    let report = query
        .probe
        .as_deref()
        .ok_or("The proxy has no readable video")?;
    check_duration(report, query.expected_duration_us)?;
    record(report, query.file_bytes, &query.fingerprint, query.source)
}

pub fn record(
    report: &FileReport,
    file_bytes: u64,
    fingerprint: &str,
    source: Option<ColourTags>,
) -> Result<Manifest, String> {
    if fingerprint.is_empty() {
        return Err("The proxy job has no source fingerprint".into());
    }
    let video = report.video().ok_or("The proxy has no video track")?;
    let signal = video.signal();
    if classify(signal) != Class::Sdr {
        return Err(format!("The proxy is not tagged as SDR: {signal:?}"));
    }
    Ok(Manifest {
        version: VERSION,
        source_fingerprint: fingerprint.to_owned(),
        baked: identity::baked_for(source).to_owned(),
        file_bytes,
        mime: video.mime.clone(),
        profile: video.profile,
        bit_depth: video.bit_depth(),
        width: report.width,
        height: report.height,
        duration_us: report.duration_us,
        signal,
    })
}

fn check_duration(report: &FileReport, expected: Option<i64>) -> Result<(), String> {
    match expected {
        Some(expected) if !report.duration_matches(expected) => Err(format!(
            "The joined proxy lasts {} us, expected {expected} us",
            report.duration_us
        )),
        _ => Ok(()),
    }
}
