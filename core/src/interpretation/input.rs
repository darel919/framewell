use super::evidence::{Fact, Provenance, SignalFacts};
use crate::model::{
    Clip, ColourIntent, ColourSignal, DecoderColourEvidence, InputOverride, LutKind, Media,
    PreMapping, SourceProfile,
};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum InputConfidence {
    ClipOverride,
    AssetOverride,
    Detected,
    AcceptedAssumption,
    Unresolved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AlphaConvention {
    Opaque,
    Unknown,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EffectiveInput<'a> {
    pub asset_fingerprint: &'a str,
    pub source_revision: u64,
    pub signal: ColourSignal,
    pub alpha: AlphaConvention,
    pub camera_profile: SourceProfile,
    pub conversion_lut: Option<&'a str>,
    pub clip_override: Option<InputOverride>,
    pub asset_override: Option<InputOverride>,
    pub accepted_assumption: Option<InputOverride>,
    pub confidence: InputConfidence,
    pub facts: SignalFacts,
    pub decoder: Option<&'a DecoderColourEvidence>,
    pub pre_mapping: PreMapping,
}

pub fn effective_input<'a>(media: &'a Media, clip: &'a Clip) -> EffectiveInput<'a> {
    let evidence = media.colour_evidence.as_deref();
    let facts = SignalFacts::from_evidence(evidence);
    let (signal, confidence) = resolve(&facts, media, clip);
    EffectiveInput {
        asset_fingerprint: &media.edge_hash,
        source_revision: media.source_revision.unwrap_or(0),
        signal,
        alpha: if media.kind == crate::model::MediaKind::Video {
            AlphaConvention::Opaque
        } else {
            AlphaConvention::Unknown
        },
        camera_profile: clip.source_profile,
        conversion_lut: (clip.lut_kind == LutKind::Conversion)
            .then_some(clip.lut_path.as_deref())
            .flatten(),
        clip_override: clip.input_override.clone(),
        asset_override: media.input_override.clone(),
        accepted_assumption: media.accepted_input.clone(),
        confidence,
        facts,
        decoder: evidence.and_then(|evidence| evidence.decoder.as_ref()),
        pre_mapping: clip.pre_mapping,
    }
}

fn resolve(facts: &SignalFacts, media: &Media, clip: &Clip) -> (ColourSignal, InputConfidence) {
    let clip_input = clip
        .input_override
        .as_ref()
        .map(|input| input.signal)
        .unwrap_or_default();
    let asset = media
        .input_override
        .as_ref()
        .map(|input| input.signal)
        .unwrap_or_default();
    let assumption = media
        .accepted_input
        .as_ref()
        .map(|input| input.signal)
        .unwrap_or_default();
    let (primaries, p) = field(
        &facts.primaries,
        clip_input.primaries,
        asset.primaries,
        assumption.primaries,
    );
    let (transfer, t) = field(
        &facts.transfer,
        clip_input.transfer,
        asset.transfer,
        assumption.transfer,
    );
    let (matrix, m) = field(
        &facts.matrix,
        clip_input.matrix,
        asset.matrix,
        assumption.matrix,
    );
    let (full_range, r) = field(
        &facts.full_range,
        clip_input.full_range,
        asset.full_range,
        assumption.full_range,
    );
    let confidence = [
        InputConfidence::Unresolved,
        InputConfidence::AcceptedAssumption,
        InputConfidence::ClipOverride,
        InputConfidence::AssetOverride,
        InputConfidence::Detected,
    ]
    .into_iter()
    .find(|confidence| [p, t, m, r].contains(confidence))
    .unwrap_or(InputConfidence::Unresolved);
    (
        ColourSignal {
            primaries,
            transfer,
            matrix,
            full_range,
        },
        confidence,
    )
}

fn field<T: Copy + Eq>(
    detected: &Fact<T>,
    clip: Option<T>,
    asset: Option<T>,
    assumption: Option<T>,
) -> (Option<T>, InputConfidence) {
    let independently_supported = detected.value.is_some_and(|value| {
        detected.observations.iter().any(|(provenance, observed)| {
            *provenance != Provenance::AndroidFormat && *observed == value
        })
    });
    match (
        clip,
        asset,
        detected.value,
        assumption,
        independently_supported,
    ) {
        (Some(value), _, _, _, _) => (Some(value), InputConfidence::ClipOverride),
        (_, Some(value), _, _, _) => (Some(value), InputConfidence::AssetOverride),
        (_, _, Some(_), Some(value), false) => (Some(value), InputConfidence::AcceptedAssumption),
        (_, _, Some(value), _, true) => (Some(value), InputConfidence::Detected),
        (_, _, Some(value), _, false) => (Some(value), InputConfidence::Unresolved),
        (_, _, _, Some(value), _) => (Some(value), InputConfidence::AcceptedAssumption),
        _ => (None, InputConfidence::Unresolved),
    }
}

pub fn recognized_master(signal: ColourSignal) -> Option<ColourIntent> {
    let matrix = signal.matrix?;
    if !signal.full_range? && matrix == 0 {
        return None;
    }
    match (signal.primaries?, signal.transfer?, matrix) {
        (1, 1 | 6, 0 | 1 | 5 | 6) => Some(ColourIntent::Rec709),
        (9, 16, 0 | 9) => Some(ColourIntent::Pq),
        (9, 18, 0 | 9) => Some(ColourIntent::Hlg),
        _ => None,
    }
}

pub fn signal_for(intent: ColourIntent, full_range: bool) -> Option<ColourSignal> {
    let (primaries, transfer, matrix) = match intent {
        ColourIntent::Automatic => return None,
        ColourIntent::Rec709 => (1, 1, 1),
        ColourIntent::Pq => (9, 16, 9),
        ColourIntent::Hlg => (9, 18, 9),
    };
    Some(ColourSignal {
        primaries: Some(primaries),
        transfer: Some(transfer),
        matrix: Some(matrix),
        full_range: Some(full_range),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ColourObservation, SourceColorEvidence};

    #[test]
    fn platform_only_colour_facts_remain_unresolved_until_an_assumption_is_accepted() {
        let signal = ColourSignal {
            primaries: Some(9),
            transfer: Some(16),
            matrix: Some(9),
            full_range: Some(false),
        };
        let mut media = Media {
            kind: crate::model::MediaKind::Video,
            colour_evidence: Some(Box::new(SourceColorEvidence {
                android_format: Some(ColourObservation {
                    signal,
                    ..ColourObservation::default()
                }),
                ..SourceColorEvidence::default()
            })),
            ..Media::default()
        };
        let clip = Clip::default();

        let unresolved = effective_input(&media, &clip);
        assert_eq!(unresolved.confidence, InputConfidence::Unresolved);
        assert_eq!(unresolved.signal, signal);

        let assumed = ColourSignal {
            primaries: Some(1),
            transfer: Some(1),
            matrix: Some(1),
            full_range: Some(false),
        };
        media.accepted_input = Some(InputOverride { signal: assumed });
        let accepted = effective_input(&media, &clip);
        assert_eq!(accepted.confidence, InputConfidence::AcceptedAssumption);
        assert_eq!(accepted.signal, assumed);

        media.accepted_input = None;
        media
            .colour_evidence
            .as_mut()
            .expect("platform evidence exists")
            .codec
            .push(ColourObservation {
                signal,
                ..ColourObservation::default()
            });
        let detected = effective_input(&media, &clip);
        assert_eq!(detected.confidence, InputConfidence::Detected);
        assert_eq!(detected.signal, signal);
    }
}
