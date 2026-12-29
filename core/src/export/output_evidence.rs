use super::bitstream::Signal;
use super::colour::{AndroidFormat, Decode};
use super::delivery::DeliveryTarget;
use super::issue::Reported;
use super::mp4::Inspection;
use super::range::ExportRange;
use super::signal::{ReadSignal, android_signal, signal_fields, signal_name};
use serde::Serialize;
use serde_json::{Value, json};

pub const OUTPUT_EVIDENCE_VERSION: u32 = 4;
const UNAVAILABLE: &str = "unavailable";
const SUMMARY_KEYS: [&str; 8] = [
    "sequenceRevision",
    "timeUs",
    "frameIndex",
    "planHash",
    "stage",
    "segmentPtsUs",
    "signal",
    "faultStatus",
];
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
    pub first_frame_evidence: Option<Value>,
    pub segment_frames: Vec<Value>,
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

pub fn segment_frames(segments: &[Value]) -> Vec<Value> {
    segments
        .iter()
        .enumerate()
        .map(|(segment, value)| {
            json!({
                "segment": segment,
                "first": frame_summary(value.get("firstFrameEvidence")),
                "last": frame_summary(value.get("frameEvidence")),
            })
        })
        .collect()
}

fn frame_summary(frame: Option<&Value>) -> Value {
    let Some(frame) = frame.filter(|frame| !frame.is_null()) else {
        return Value::Null;
    };
    Value::Object(
        SUMMARY_KEYS
            .iter()
            .map(|key| {
                (
                    (*key).to_owned(),
                    frame.get(*key).cloned().unwrap_or(Value::Null),
                )
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_segment_summarises_its_first_and_last_frame() {
        let segments = [json!({
            "firstFrameEvidence": {"timeUs": 0, "stage": "encoderInput", "planHash": "00", "dimensions": {"width": 1}},
            "frameEvidence": {"timeUs": 40000, "stage": "encoderInput", "faultStatus": "clear"}
        })];
        let frames = segment_frames(&segments);
        assert_eq!(frames[0]["first"]["timeUs"], 0);
        assert_eq!(frames[0]["last"]["timeUs"], 40000);
        assert!(frames[0]["first"].get("dimensions").is_none());
    }

    #[test]
    fn a_segment_without_first_frame_evidence_reports_null_instead_of_a_guess() {
        let frames = segment_frames(&[json!({"frameEvidence": {"timeUs": 40000}})]);
        assert_eq!(frames[0]["first"], Value::Null);
        assert_eq!(frames[0]["last"]["timeUs"], 40000);
    }
}
