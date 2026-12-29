use super::probe::{
    AndroidColour, DecoderProbe, android_evidence, container_facts, select_video_track,
};
use super::{
    InputConfidence, SampleEncoding, consider_timeline, effective_input, recognized_master,
    sequence_color, signal_for,
};
use crate::export::impact_of_master_change;
use crate::model::{
    Clip, ColourIntent, ColourObservation, DynamicHdr, InputOverride, Media, Project, Sequence,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Request {
    InspectInput {
        media: Box<Media>,
        clip: Box<Clip>,
    },
    InspectSequence {
        sequence: Box<Sequence>,
        intent: Option<ColourIntent>,
    },
    MasterChangeImpact {
        from: ColourIntent,
        to: ColourIntent,
    },
    SequenceMasterChangeImpact {
        project: Box<Project>,
        sequence_id: String,
        intent: ColourIntent,
    },
    InputPreset {
        intent: ColourIntent,
        full_range: bool,
        #[serde(default)]
        rgb: bool,
    },
    SelectVideoTrack {
        tracks: Vec<Option<String>>,
        mime: String,
    },
    ProbeAndroid {
        track_index: u32,
        stream_id: Option<u32>,
        mime: String,
        fd: Option<i32>,
        offset: i64,
        length: i64,
        format: AndroidColour,
        decoder: Option<DecoderProbe>,
    },
    InspectStill {
        fd: i32,
        offset: i64,
        length: i64,
    },
}

pub fn call(request: Value) -> Result<Value, String> {
    Ok(
        match serde_json::from_value(request).map_err(|error| error.to_string())? {
            Request::InspectInput { media, clip } => {
                let input = effective_input(&media, &clip);
                json!({
                    "master": (input.confidence != InputConfidence::Unresolved)
                        .then(|| recognized_master(input.signal))
                        .flatten(),
                    "encoding": SampleEncoding::of(input.signal),
                    "clipChoice": choice(clip.input_override.as_ref()),
                    "assetChoice": choice(media.input_override.as_ref()),
                    "assumedChoice": choice(media.accepted_input.as_ref()),
                    "dynamicMetadataUnsupported": has_dynamic_metadata(&media),
                    "metadataLimitations": metadata_limitations(&media),
                    "effective": input,
                })
            }
            Request::InspectSequence {
                mut sequence,
                intent,
            } => {
                if let Some(intent) = intent {
                    sequence.colour_policy.intent = intent;
                }
                json!(sequence_color(&sequence)?)
            }
            Request::MasterChangeImpact { from, to } => {
                json!(impact_of_master_change(from, to))
            }
            Request::SequenceMasterChangeImpact {
                project,
                sequence_id,
                intent,
            } => {
                let mut proposed = project
                    .sequence(&sequence_id)
                    .cloned()
                    .ok_or_else(|| "sequence for master change was not found".to_owned())?;
                let from = proposed
                    .colour_policy
                    .master()
                    .unwrap_or(ColourIntent::Automatic);
                proposed.colour_policy.intent = intent;
                if intent == ColourIntent::Automatic {
                    consider_timeline(&project, &mut proposed);
                }
                let to = proposed
                    .colour_policy
                    .master()
                    .unwrap_or(ColourIntent::Automatic);
                json!(impact_of_master_change(from, to))
            }
            Request::InputPreset {
                intent,
                full_range,
                rgb,
            } => {
                json!(signal_for(intent, full_range || rgb).map(|mut signal| {
                    if rgb {
                        signal.matrix = Some(0);
                    }
                    InputOverride { signal }
                }))
            }
            Request::SelectVideoTrack { tracks, mime } => {
                json!(select_video_track(&tracks, &mime))
            }
            Request::ProbeAndroid {
                track_index,
                stream_id,
                mime,
                fd,
                offset,
                length,
                format,
                decoder,
            } => {
                let container = container_facts(fd, offset, length, &mime, stream_id);
                json!(android_evidence(
                    track_index,
                    &mime,
                    stream_id,
                    container,
                    format,
                    decoder
                ))
            }
            Request::InspectStill { fd, offset, length } => {
                let evidence = crate::color::still::inspect_fd(fd, offset, length)
                    .as_ref()
                    .map(crate::model::StillEvidence::from);
                json!(evidence)
            }
        },
    )
}

fn choice(input: Option<&InputOverride>) -> Option<ColourIntent> {
    input.and_then(|input| recognized_master(input.signal))
}

fn has_dynamic_metadata(media: &Media) -> bool {
    let Some(evidence) = media.colour_evidence.as_deref() else {
        return false;
    };
    evidence
        .dynamic_hdr
        .is_some_and(|dynamic_hdr| dynamic_hdr != DynamicHdr::GainMap)
        || evidence
            .container
            .iter()
            .chain(&evidence.codec)
            .any(|observation| observation.dynamic_metadata == Some(true))
        || evidence
            .android_format
            .as_ref()
            .is_some_and(|observation| observation.dynamic_metadata == Some(true))
        || evidence
            .decoder
            .as_ref()
            .is_some_and(|decoder| decoder.output.dynamic_metadata == Some(true))
}

fn metadata_limitations(media: &Media) -> Vec<&'static str> {
    let Some(evidence) = media.colour_evidence.as_deref() else {
        return Vec::new();
    };
    let observations: Vec<&ColourObservation> = evidence
        .container
        .iter()
        .chain(&evidence.codec)
        .chain(evidence.android_format.iter())
        .chain(evidence.decoder.as_ref().map(|decoder| &decoder.output))
        .collect();
    let mut unsupported = Vec::new();
    if observations
        .iter()
        .any(|observation| observation.icc == Some(true))
    {
        unsupported.push("iccProfile");
    }
    if evidence.dynamic_hdr == Some(DynamicHdr::GainMap)
        || observations
            .iter()
            .any(|observation| observation.gain_map == Some(true))
    {
        unsupported.push("gainMap");
    }
    if evidence
        .dynamic_hdr
        .is_some_and(|dynamic_hdr| dynamic_hdr != DynamicHdr::GainMap)
        || observations
            .iter()
            .any(|observation| observation.dynamic_metadata == Some(true))
    {
        unsupported.push("dynamicMetadata");
    }
    unsupported
}
