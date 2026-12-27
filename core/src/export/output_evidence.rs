use super::bitstream::Signal;
use super::colour::{AndroidFormat, Decode};
use super::delivery::DeliveryTarget;
use super::issue::Reported;
use super::mp4::Inspection;
use super::range::ExportRange;
use super::signal::{ReadSignal, android_signal, signal_fields, signal_name};
use serde::Serialize;
use serde_json::Value;

pub const OUTPUT_EVIDENCE_VERSION: u32 = 3;
const UNAVAILABLE: &str = "unavailable";
const UNSPECIFIED: &str = "unspecified";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputEvidence<'a> {
    pub version: u32,
    pub target: Option<&'a DeliveryTarget>,
    pub tags: Vec<TagRow>,
    pub file: Option<&'a Inspection>,
    pub android: Option<&'a AndroidFormat>,
    pub decode: Option<&'a Decode>,
    pub faults: &'a [Value],
    pub encoder: Option<&'a Value>,
    pub frame_evidence: Option<Value>,
    pub render_decision: Option<&'a Value>,
    pub range: Option<ExportRange>,
    pub route: Option<&'a str>,
    pub segment: Option<usize>,
    pub segments: &'a [Value],
    pub final_mux: bool,
    pub metadata_disclosure: Option<&'static str>,
    pub dynamic_metadata_disclosure: Option<&'static str>,
    pub decision: &'static str,
    pub issue: Option<&'a Reported<'a>>,
    pub lossy: Value,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TagRow {
    pub field: &'static str,
    pub expected: String,
    pub container: String,
    pub bitstream: String,
    pub android: String,
}

pub fn tag_rows(
    target: &DeliveryTarget,
    file: Option<&Inspection>,
    android: Option<&AndroidFormat>,
) -> Vec<TagRow> {
    let track = file.and_then(|inspection| inspection.tracks.first());
    let platform = android.map(android_signal);
    signal_fields(target)
        .into_iter()
        .map(|(field, expected, read)| TagRow {
            field,
            expected: signal_name(field, expected),
            container: track.map_or_else(
                || UNAVAILABLE.to_owned(),
                |sample| observed(field, sample.container_colour.iter(), read),
            ),
            bitstream: track.map_or_else(
                || UNAVAILABLE.to_owned(),
                |sample| {
                    observed(
                        field,
                        sample.headers.iter().map(|header| &header.signal),
                        read,
                    )
                },
            ),
            android: platform.as_ref().map_or_else(
                || UNAVAILABLE.to_owned(),
                |signal| platform_reading(field, signal, read),
            ),
        })
        .collect()
}

fn platform_reading(field: &str, signal: &Signal, read: ReadSignal) -> String {
    read(signal).map_or_else(|| UNAVAILABLE.to_owned(), |code| signal_name(field, code))
}

fn observed<'a>(
    field: &str,
    signals: impl Iterator<Item = &'a Signal>,
    read: ReadSignal,
) -> String {
    let readings: Vec<String> = signals
        .map(|signal| match read(signal) {
            Some(code) => signal_name(field, code),
            None => UNSPECIFIED.to_owned(),
        })
        .collect();
    if readings.is_empty() {
        UNAVAILABLE.to_owned()
    } else {
        readings.join(", ")
    }
}
