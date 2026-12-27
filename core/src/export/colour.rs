use super::delivery::DeliveryTarget;
use super::mp4::{Inspection, SampleDescription};
use super::range::ExportRange;
use super::signal::colour_issue;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Observations {
    pub file: Option<Inspection>,
    pub android: Option<AndroidFormat>,
    pub decode: Option<Decode>,
    #[serde(default)]
    pub faults: Vec<Value>,
    pub encoder: Option<Value>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AndroidFormat {
    pub mime: Option<String>,
    pub standard: Option<i32>,
    pub transfer: Option<i32>,
    pub range: Option<i32>,
    pub profile: Option<i32>,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub pixel_format: Option<i32>,
    pub hdr_static: bool,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Decode {
    pub samples: usize,
    pub first_us: Option<i64>,
    pub last_us: Option<i64>,
    pub failure: Option<String>,
    pub format_changes: Vec<Value>,
    #[serde(default, skip_serializing)]
    pub timestamps_us: Vec<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    pub field: &'static str,
    pub expected: String,
    pub observed: String,
    pub source: String,
    pub reason: Reason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    Missing,
    Unspecified,
    Unsupported,
    Contradictory,
    Mismatch,
    Failed,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputEvidence<'a> {
    pub target: Option<&'a DeliveryTarget>,
    pub file: Option<&'a Inspection>,
    pub android: Option<&'a AndroidFormat>,
    pub decode: Option<&'a Decode>,
    pub faults: &'a [Value],
    pub encoder: Option<&'a Value>,
    pub range: Option<ExportRange>,
    pub route: Option<&'a str>,
    pub segment: Option<usize>,
    pub segments: &'a [Value],
    pub final_mux: bool,
    pub metadata_disclosure: Option<&'static str>,
    pub decision: &'static str,
    pub issue: Option<&'a super::issue::Issue>,
    pub recovery: Option<&'static str>,
}

impl Observations {
    pub fn first_issue(&self, target: &DeliveryTarget, video: &[i64]) -> Option<Finding> {
        let Some(file) = &self.file else {
            return Some(finding(
                "container",
                "inspectable MP4",
                "unavailable",
                "file",
                Reason::Unsupported,
            ));
        };
        verify("container", "mp4", &file.container, "container")
            .or_else(|| verify("sampleCount", video.len(), file.samples, "MP4 sample table"))
            .or_else(|| self.encoder_issue(target))
            .or_else(|| self.decode_issue(video))
            .or_else(|| self.track_issue(target, &file.tracks))
    }

    fn encoder_issue(&self, target: &DeliveryTarget) -> Option<Finding> {
        let encoder = self.encoder.as_ref()?;
        if let Some(mime) = encoder.get("videoMime").and_then(Value::as_str)
            && let Some(issue) = verify("codec", &target.mime, mime, "Media3 encoder")
        {
            return Some(issue);
        }
        encoder
            .get("fallbacks")?
            .as_array()?
            .iter()
            .find_map(|fallback| {
                let effective = fallback.get("effective")?;
                let original = fallback.get("original")?;
                ["videoMime", "hdrMode", "height"]
                    .into_iter()
                    .find_map(|field| {
                        (original.get(field) != effective.get(field)).then(|| {
                            finding(
                                field,
                                plain(original.get(field)),
                                plain(effective.get(field)),
                                "Media3 fallback",
                                Reason::Mismatch,
                            )
                        })
                    })
            })
    }

    fn decode_issue(&self, video: &[i64]) -> Option<Finding> {
        let Some(decode) = &self.decode else {
            return Some(finding(
                "decode",
                "decoded stream",
                "unavailable",
                "decoder",
                Reason::Missing,
            ));
        };
        if let Some(failure) = &decode.failure {
            return Some(finding(
                "decode",
                "decoded stream",
                failure,
                "decoder",
                Reason::Failed,
            ));
        }
        let mut decoded = decode.timestamps_us.clone();
        decoded.sort_unstable();
        if let Some((&expected, &observed)) = video.iter().zip(&decoded).find(|(a, b)| a != b) {
            return Some(finding(
                "decodedPts",
                expected,
                observed,
                "decoder",
                Reason::Mismatch,
            ));
        }
        if decoded.len() != video.len() {
            return Some(finding(
                "decodedSampleCount",
                video.len(),
                decoded.len(),
                "decoder",
                Reason::Mismatch,
            ));
        }
        if decode
            .format_changes
            .windows(2)
            .any(|pair| pair[0] != pair[1])
        {
            return Some(finding(
                "decoderFormat",
                "constant format",
                json!(decode.format_changes),
                "decoder",
                Reason::Mismatch,
            ));
        }
        verify("decodedSampleCount", video.len(), decode.samples, "decoder")
            .or_else(|| {
                verify(
                    "firstDecodedPts",
                    format!("{:?}", video.first()),
                    format!("{:?}", decode.first_us),
                    "decoder",
                )
            })
            .or_else(|| {
                verify(
                    "lastDecodedPts",
                    format!("{:?}", video.last()),
                    format!("{:?}", decode.last_us),
                    "decoder",
                )
            })
    }

    fn track_issue(
        &self,
        target: &DeliveryTarget,
        tracks: &[SampleDescription],
    ) -> Option<Finding> {
        if tracks.is_empty() {
            return Some(finding(
                "video",
                "coded track",
                "unavailable",
                "container",
                Reason::Missing,
            ));
        }
        let android = self.android.as_ref();
        if let Some(mime) = android.and_then(|raw| raw.mime.as_ref())
            && let Some(issue) = verify("codec", &target.mime, mime, "Android MediaFormat")
        {
            return Some(issue);
        }
        tracks
            .iter()
            .find_map(|track| track_issue(target, track, android))
    }

    pub fn fault_issue(&self) -> Option<Finding> {
        (!self.faults.is_empty()).then(|| {
            finding(
                "requiredEffect",
                "all required effects completed",
                json!(self.faults),
                "render fault ledger",
                Reason::Failed,
            )
        })
    }
}

fn track_issue(
    target: &DeliveryTarget,
    track: &SampleDescription,
    android: Option<&AndroidFormat>,
) -> Option<Finding> {
    verify("codec", &target.mime, &track.mime, "sample description")
        .or_else(|| header_issue(target, track))
        .or_else(|| rotation_issue(track))
        .or_else(|| colour_issue(target, track, android))
        .or_else(|| {
            (track.hdr_metadata || android.is_some_and(|raw| raw.hdr_static)).then(|| {
                finding(
                    "hdrMetadata",
                    "omit unverified metadata",
                    "metadata present",
                    "encoded video",
                    Reason::Unsupported,
                )
            })
        })
}

fn rotation_issue(track: &SampleDescription) -> Option<Finding> {
    match track.display_rotation {
        Some(0) => None,
        Some(degrees) => Some(finding(
            "displayRotation",
            "0",
            degrees.to_string(),
            "sample description",
            Reason::Mismatch,
        )),
        None => Some(finding(
            "displayRotation",
            "0",
            "unsupported",
            "sample description",
            Reason::Unsupported,
        )),
    }
}

fn header_issue(target: &DeliveryTarget, track: &SampleDescription) -> Option<Finding> {
    if track.headers.is_empty() {
        return Some(finding(
            "codecHeader",
            "coded sequence header",
            "unavailable",
            "bitstream",
            Reason::Missing,
        ));
    }
    track.headers.iter().find_map(|header| {
        verify("depth", target.depth, header.depth, "bitstream")
            .or_else(|| verify("profile", target.profile, header.profile, "bitstream"))
            .or_else(|| {
                verify(
                    "subsampling",
                    target.subsampling,
                    header.subsampling,
                    "bitstream",
                )
            })
    })
}

fn verify(
    field: &'static str,
    expected: impl ToString,
    observed: impl ToString,
    source: &str,
) -> Option<Finding> {
    let expected = expected.to_string();
    let observed = observed.to_string();
    (expected != observed).then(|| finding(field, expected, observed, source, Reason::Mismatch))
}

fn plain(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(text)) => text.clone(),
        Some(value) => value.to_string(),
        None => "unavailable".to_owned(),
    }
}

pub fn finding(
    field: &'static str,
    expected: impl ToString,
    observed: impl ToString,
    source: impl Into<String>,
    reason: Reason,
) -> Finding {
    Finding {
        field,
        expected: expected.to_string(),
        observed: observed.to_string(),
        source: source.into(),
        reason,
    }
}
