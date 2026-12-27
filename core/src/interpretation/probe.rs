use crate::export::matroska;
use crate::export::mp4::{self, SampleDescription};
use crate::model::{ColourObservation, ColourSignal, DecoderColourEvidence, SourceColorEvidence};
use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct AndroidColour {
    standard: Option<i32>,
    transfer: Option<i32>,
    range: Option<i32>,
    static_metadata: Option<bool>,
    dynamic_metadata: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct DecoderProbe {
    format: AndroidColour,
    pixel_format: i32,
}

pub(super) fn select_video_track(tracks: &[Option<String>], mime: &str) -> Option<u32> {
    let (index, first) = tracks.iter().enumerate().find_map(|(index, track)| {
        let track = track.as_deref()?;
        track.starts_with("video/").then_some((index, track))
    })?;
    (first == mime).then(|| u32::try_from(index).ok()).flatten()
}

pub(super) fn container_facts(
    fd: Option<i32>,
    offset: i64,
    length: i64,
    mime: &str,
    track_id: Option<u32>,
) -> Option<SampleDescription> {
    let fd = fd.filter(|fd| *fd >= 0)?;
    let start = u64::try_from(offset).ok()?;
    let length = u64::try_from(length).ok();
    let path = format!("/proc/self/fd/{fd}");
    let path = Path::new(&path);
    mp4::probe(path, start, length, track_id, mime)
        .or_else(|| matroska::probe(path, start, length, track_id, mime))
}

pub(super) fn android_evidence(
    track_index: u32,
    stream_id: Option<u32>,
    container: Option<SampleDescription>,
    format: AndroidColour,
    decoder: Option<DecoderProbe>,
) -> SourceColorEvidence {
    let mut evidence = SourceColorEvidence {
        track_index,
        stream_id,
        android_format: Some(format.into_observation()),
        decoder: decoder.map(DecoderProbe::into_evidence),
        ..SourceColorEvidence::default()
    };
    if let Some(description) = container {
        evidence
            .container
            .extend(container_observations(&description));
        evidence.codec.extend(
            description
                .headers
                .into_iter()
                .map(|header| ColourObservation {
                    signal: header.signal,
                    bit_depth: Some(header.depth),
                    subsampling: subsampling_name(header.subsampling),
                    chroma_siting: header.chroma_siting,
                    ..ColourObservation::default()
                }),
        );
    }
    evidence
}

fn container_observations(description: &SampleDescription) -> Vec<ColourObservation> {
    let mut observations: Vec<ColourObservation> = description
        .container_colour
        .iter()
        .map(|&signal| ColourObservation {
            signal,
            ..ColourObservation::default()
        })
        .collect();
    observations.push(ColourObservation {
        icc: Some(description.icc),
        ..ColourObservation::default()
    });
    observations
}

fn subsampling_name(code: u8) -> Option<String> {
    let name = match code {
        0 => "400",
        1 => "420",
        2 => "422",
        3 => "444",
        _ => return None,
    };
    Some(name.to_owned())
}

impl AndroidColour {
    fn into_observation(self) -> ColourObservation {
        ColourObservation {
            platform_codes: [
                ("standard", self.standard),
                ("transfer", self.transfer),
                ("range", self.range),
            ]
            .into_iter()
            .filter_map(|(key, value)| value.map(|value| (key.to_owned(), value)))
            .collect(),
            signal: ColourSignal {
                primaries: self.standard.map(|value| match value {
                    1 => 1,
                    2 | 3 => 5,
                    4 | 5 => 6,
                    6 => 9,
                    10 => 12,
                    _ => u16::MAX,
                }),
                transfer: self.transfer.and_then(|value| match value {
                    3 => None,
                    6 => Some(16),
                    7 => Some(18),
                    _ => Some(u16::MAX),
                }),
                full_range: match self.range {
                    Some(1) => Some(true),
                    Some(2) => Some(false),
                    _ => None,
                },
                matrix: None,
            },
            static_metadata: self.static_metadata,
            dynamic_metadata: self.dynamic_metadata,
            ..ColourObservation::default()
        }
    }
}

impl DecoderProbe {
    fn into_evidence(self) -> DecoderColourEvidence {
        let mut output = self.format.into_observation();
        match self.pixel_format {
            35 => {
                output.bit_depth = Some(8);
                output.subsampling = Some("420".into());
            }
            54 => {
                output.bit_depth = Some(10);
                output.subsampling = Some("420".into());
            }
            _ => {}
        }
        DecoderColourEvidence {
            output,
            pixel_format: self.pixel_format,
            transformations: None,
        }
    }
}
