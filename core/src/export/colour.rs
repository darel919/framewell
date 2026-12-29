use super::delivery::DeliveryTarget;
use super::light::{ContentLight, metadata_issue};
use super::mp4::{Inspection, SampleDescription};
use super::signal::colour_issue;
use serde::{Deserialize, Serialize};
use serde_json::Value;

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

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub field: &'static str,
    pub expected: FieldValue,
    pub observed: FieldValue,
    pub source: Source,
    pub reason: Reason,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum FieldValue {
    Code(&'static str),
    Number(i64),
    Text(String),
}

impl From<&'static str> for FieldValue {
    fn from(code: &'static str) -> Self {
        Self::Code(code)
    }
}

impl From<String> for FieldValue {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<i32> for FieldValue {
    fn from(number: i32) -> Self {
        Self::Number(i64::from(number))
    }
}

impl From<i64> for FieldValue {
    fn from(number: i64) -> Self {
        Self::Number(number)
    }
}

impl From<usize> for FieldValue {
    fn from(number: usize) -> Self {
        Self::Number(i64::try_from(number).unwrap_or(i64::MAX))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Source {
    File,
    Container,
    ContainerOrBitstream,
    Mp4SampleTable,
    Media3Encoder,
    Media3Fallback,
    Decoder,
    SampleDescription,
    Bitstream,
    AndroidMediaFormat,
    RenderFaultLedger,
    EncodedVideo,
    EncodedAudio,
    ExportPlan,
    SequencePolicy,
    #[serde(rename = "sourceMedia")]
    Media,
    EncoderCatalog,
    RendererAvailability,
    Segment(usize),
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

impl Observations {
    pub fn first_issue(
        &self,
        target: &DeliveryTarget,
        light: Option<ContentLight>,
        video: &[i64],
    ) -> Option<Finding> {
        let Some(file) = &self.file else {
            return Some(finding(
                "container",
                "inspectableMp4",
                "unavailable",
                Source::File,
                Reason::Unsupported,
            ));
        };
        verify("container", "mp4", &file.container, Source::Container)
            .or_else(|| {
                verify(
                    "sampleCount",
                    video.len(),
                    file.samples,
                    Source::Mp4SampleTable,
                )
            })
            .or_else(|| self.encoder_issue(target))
            .or_else(|| self.decode_issue(video))
            .or_else(|| self.decoder_colour_issue(target))
            .or_else(|| self.track_issue(target, light, &file.tracks))
    }

    fn encoder_issue(&self, target: &DeliveryTarget) -> Option<Finding> {
        let encoder = self.encoder.as_ref()?;
        if let Some(mime) = encoder.get("videoMime").and_then(Value::as_str)
            && let Some(issue) = verify("codec", &target.mime, mime, Source::Media3Encoder)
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
                                Source::Media3Fallback,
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
                "decodedStream",
                "unavailable",
                Source::Decoder,
                Reason::Missing,
            ));
        };
        if decode.failure.is_some() {
            return Some(finding(
                "decode",
                "decodedStream",
                "decodeFailed",
                Source::Decoder,
                Reason::Failed,
            ));
        }
        if decode
            .format_changes
            .windows(2)
            .any(|pair| pair[0] != pair[1])
        {
            return Some(finding(
                "decoderFormat",
                "constantFormat",
                "changedFormat",
                Source::Decoder,
                Reason::Mismatch,
            ));
        }
        let mut decoded = decode.timestamps_us.clone();
        decoded.sort_unstable();
        if let Some((&expected, &observed)) = video.iter().zip(&decoded).find(|(a, b)| a != b) {
            return Some(finding(
                "decodedPts",
                expected,
                observed,
                Source::Decoder,
                Reason::Mismatch,
            ));
        }
        if decoded.len() != video.len() {
            return Some(finding(
                "decodedSampleCount",
                video.len(),
                decoded.len(),
                Source::Decoder,
                Reason::Mismatch,
            ));
        }
        verify(
            "decodedSampleCount",
            video.len(),
            decode.samples,
            Source::Decoder,
        )
        .or_else(|| {
            verify_timestamp(
                "firstDecodedPts",
                video.first().copied(),
                decode.first_us,
                Source::Decoder,
            )
        })
        .or_else(|| {
            verify_timestamp(
                "lastDecodedPts",
                video.last().copied(),
                decode.last_us,
                Source::Decoder,
            )
        })
    }

    fn decoder_colour_issue(&self, target: &DeliveryTarget) -> Option<Finding> {
        let decode = self.decode.as_ref()?;
        for observed in &decode.format_changes {
            let format = match serde_json::from_value::<AndroidFormat>(observed.clone()) {
                Ok(format) => format,
                Err(_) => {
                    return Some(finding(
                        "decoderFormat",
                        "inspectableColourFormat",
                        "unavailable",
                        Source::Decoder,
                        Reason::Unsupported,
                    ));
                }
            };
            if let Some(issue) = super::signal::decoded_colour_issue(target, &format) {
                return Some(issue);
            }
        }
        None
    }

    fn track_issue(
        &self,
        target: &DeliveryTarget,
        light: Option<ContentLight>,
        tracks: &[SampleDescription],
    ) -> Option<Finding> {
        if tracks.is_empty() {
            return Some(finding(
                "video",
                "codedTrack",
                "unavailable",
                Source::Container,
                Reason::Missing,
            ));
        }
        let android = self.android.as_ref();
        if let Some(mime) = android.and_then(|raw| raw.mime.as_ref())
            && let Some(issue) = verify("codec", &target.mime, mime, Source::AndroidMediaFormat)
        {
            return Some(issue);
        }
        tracks
            .iter()
            .find_map(|track| track_issue(target, track, android, light))
    }

    pub fn fault_issue(&self) -> Option<Finding> {
        (!self.faults.is_empty()).then(|| {
            finding(
                "requiredEffect",
                "allEffectsCompleted",
                "faulted",
                Source::RenderFaultLedger,
                Reason::Failed,
            )
        })
    }
}

fn track_issue(
    target: &DeliveryTarget,
    track: &SampleDescription,
    android: Option<&AndroidFormat>,
    light: Option<ContentLight>,
) -> Option<Finding> {
    verify(
        "codec",
        &target.mime,
        &track.mime,
        Source::SampleDescription,
    )
    .or_else(|| header_issue(target, track))
    .or_else(|| rotation_issue(track))
    .or_else(|| colour_issue(target, track, android))
    .or_else(|| metadata_issue(track, android, light))
}

fn rotation_issue(track: &SampleDescription) -> Option<Finding> {
    match track.display_rotation {
        Some(0) => None,
        Some(degrees) => Some(finding(
            "displayRotation",
            0_i64,
            degrees.to_string(),
            Source::SampleDescription,
            Reason::Mismatch,
        )),
        None => Some(finding(
            "displayRotation",
            0_i64,
            "unsupported",
            Source::SampleDescription,
            Reason::Unsupported,
        )),
    }
}

fn header_issue(target: &DeliveryTarget, track: &SampleDescription) -> Option<Finding> {
    if track.headers.is_empty() {
        return Some(finding(
            "codecHeader",
            "codedSequenceHeader",
            "unavailable",
            Source::Bitstream,
            Reason::Missing,
        ));
    }
    track.headers.iter().find_map(|header| {
        verify("depth", target.depth, header.depth, Source::Bitstream)
            .or_else(|| verify("profile", target.profile, header.profile, Source::Bitstream))
            .or_else(|| {
                verify(
                    "subsampling",
                    target.subsampling,
                    header.subsampling,
                    Source::Bitstream,
                )
            })
    })
}

fn verify(
    field: &'static str,
    expected: impl ToString,
    observed: impl ToString,
    source: Source,
) -> Option<Finding> {
    let expected = expected.to_string();
    let observed = observed.to_string();
    (expected != observed).then(|| finding(field, expected, observed, source, Reason::Mismatch))
}

fn verify_timestamp(
    field: &'static str,
    expected: Option<i64>,
    observed: Option<i64>,
    source: Source,
) -> Option<Finding> {
    let value =
        |sample: Option<i64>| sample.map_or(FieldValue::Code("unavailable"), FieldValue::Number);
    let expected = value(expected);
    let observed = value(observed);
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
    expected: impl Into<FieldValue>,
    observed: impl Into<FieldValue>,
    source: Source,
    reason: Reason,
) -> Finding {
    Finding {
        field,
        expected: expected.into(),
        observed: observed.into(),
        source,
        reason,
    }
}
