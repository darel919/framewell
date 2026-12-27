use crate::export::matroska;
use crate::export::mp4::{self, SampleDescription};
use crate::model::{
    ColourObservation, ColourSignal, DecoderColourEvidence, DynamicHdr, SourceColorEvidence,
};
use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct AndroidColour {
    standard: Option<i32>,
    transfer: Option<i32>,
    range: Option<i32>,
    profile: Option<i32>,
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
    if !mime.starts_with("video/") {
        return None;
    }
    let index = tracks
        .iter()
        .position(|track| track.as_deref() == Some(mime))?;
    u32::try_from(index).ok()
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
    mime: &str,
    stream_id: Option<u32>,
    container: Option<SampleDescription>,
    format: AndroidColour,
    decoder: Option<DecoderProbe>,
) -> SourceColorEvidence {
    let dynamic_hdr = classify_dynamic_hdr(mime, &format, decoder.as_ref());
    let decoder = decoder.map(|decoder| decoder.into_evidence(&format));
    let mut evidence = SourceColorEvidence {
        dynamic_hdr,
        track_index,
        mime: Some(mime.to_owned()),
        stream_id,
        android_format: Some(format.into_observation()),
        decoder,
        ..SourceColorEvidence::default()
    };
    if let Some(description) = container {
        let source_depth = description.headers.iter().map(|header| header.depth).max();
        if let (Some(source_depth), Some(decoder)) = (source_depth, evidence.decoder.as_mut())
            && decoder
                .output
                .bit_depth
                .is_some_and(|output_depth| output_depth < source_depth)
        {
            decoder
                .transformations
                .get_or_insert_with(Vec::new)
                .push("bitDepthReduced".to_owned());
        }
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
    let unidentified = unidentified_dynamic(&evidence);
    evidence.dynamic_hdr = evidence.dynamic_hdr.or(unidentified);
    evidence
}

fn unidentified_dynamic(evidence: &SourceColorEvidence) -> Option<DynamicHdr> {
    let observations: Vec<&ColourObservation> = evidence
        .container
        .iter()
        .chain(&evidence.codec)
        .chain(evidence.android_format.iter())
        .chain(evidence.decoder.as_ref().map(|decoder| &decoder.output))
        .collect();
    if observations
        .iter()
        .any(|observation| observation.gain_map == Some(true))
    {
        return Some(DynamicHdr::GainMap);
    }
    observations
        .iter()
        .any(|observation| observation.dynamic_metadata == Some(true))
        .then_some(DynamicHdr::Unknown)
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

fn classify_dynamic_hdr(
    mime: &str,
    format: &AndroidColour,
    decoder: Option<&DecoderProbe>,
) -> Option<DynamicHdr> {
    if mime == "video/dolby-vision" {
        return Some(DynamicHdr::DolbyVision);
    }
    let hdr10_plus_profile = match mime {
        "video/hevc" | "video/av01" => format.profile == Some(0x2000),
        "video/x-vnd.on2.vp9" => matches!(format.profile, Some(0x4000 | 0x8000)),
        _ => false,
    };
    (hdr10_plus_profile
        || format.dynamic_metadata == Some(true)
        || decoder.is_some_and(|decoded| decoded.format.dynamic_metadata == Some(true)))
    .then_some(DynamicHdr::Hdr10Plus)
}

impl AndroidColour {
    fn into_observation(self) -> ColourObservation {
        ColourObservation {
            platform_codes: [
                ("standard", self.standard),
                ("transfer", self.transfer),
                ("range", self.range),
                ("profile", self.profile),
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
    fn into_evidence(self, source: &AndroidColour) -> DecoderColourEvidence {
        let transformations = decoder_transformations(source, &self.format);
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
            transformations: Some(transformations),
        }
    }
}

fn decoder_transformations(source: &AndroidColour, output: &AndroidColour) -> Vec<String> {
    let mut transformations = Vec::new();
    if changed(source.standard, output.standard) {
        transformations.push("primariesChanged".to_owned());
    }
    if changed(source.transfer, output.transfer) {
        transformations.push(
            if matches!(source.transfer, Some(6 | 7)) && output.transfer == Some(3) {
                "toneMappedToSdr".to_owned()
            } else {
                "transferChanged".to_owned()
            },
        );
    }
    if changed(source.range, output.range) {
        transformations.push("rangeChanged".to_owned());
    }
    transformations
}

fn changed(before: Option<i32>, after: Option<i32>) -> bool {
    before.is_some() && after.is_some() && before != after
}

#[cfg(test)]
#[test]
fn video_dynamic_hdr_classification_requires_positive_platform_evidence() {
    let plain_pq = AndroidColour {
        standard: Some(6),
        transfer: Some(6),
        ..Default::default()
    };
    assert_eq!(classify_dynamic_hdr("video/hevc", &plain_pq, None), None);
    let plus = AndroidColour {
        profile: Some(0x2000),
        ..Default::default()
    };
    assert_eq!(
        classify_dynamic_hdr("video/hevc", &plus, None),
        Some(DynamicHdr::Hdr10Plus)
    );
    assert_eq!(
        classify_dynamic_hdr("video/dolby-vision", &plain_pq, None),
        Some(DynamicHdr::DolbyVision)
    );
}

#[test]
fn dolby_vision_without_static_metadata_is_dynamic_and_never_a_clean_hdr10_claim() {
    let format = AndroidColour {
        standard: Some(6),
        transfer: Some(6),
        ..Default::default()
    };
    let evidence = android_evidence(0, "video/dolby-vision", None, None, format, None);
    assert_eq!(evidence.dynamic_hdr, Some(DynamicHdr::DolbyVision));
    assert_eq!(
        crate::export::content::dynamic_metadata_disclosure([&evidence]),
        Some(crate::export::content::DYNAMIC_METADATA_DISCLOSURE)
    );
}

#[test]
fn a_probed_mime_selects_its_own_track_after_the_layout_changes() {
    let tracks = [
        Some("audio/mp4a-latm".to_owned()),
        Some("video/avc".to_owned()),
        Some("video/hevc".to_owned()),
    ];
    assert_eq!(select_video_track(&tracks, "video/hevc"), Some(2));
    assert_eq!(select_video_track(&tracks, "video/avc"), Some(1));
    assert_eq!(select_video_track(&tracks, "video/av01"), None);
    assert_eq!(select_video_track(&tracks, "audio/mp4a-latm"), None);
}
