use crate::interpretation::effective_input;
use crate::model::{Clip, Media, Sequence, Us};
use serde::Serialize;
use sha2::{Digest, Sha256};

const TONE_MAPPING_REVISION: u8 = 2;
const GAMUT_MAPPING_REVISION: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CacheStage {
    HeldSource,
    Thumbnail,
    AutoColor,
    Program,
    Monitor,
    PreRender,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SourceIdentity<'a> {
    stage: CacheStage,
    media_id: &'a str,
    asset_fingerprint: &'a str,
    source_revision: u64,
    selected_source: &'a str,
    time_us: Us,
    interpretation: serde_json::Value,
    legacy_colour: &'a Option<crate::model::ColourTags>,
}

pub struct Derivation<'a> {
    pub target: &'a str,
    pub display_adaptation: Option<&'a str>,
    pub graph_revision: u64,
    pub backend_precision: &'a str,
    pub lut_digest: Option<&'a str>,
    pub codec: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DerivedIdentity<'a> {
    stage: CacheStage,
    sequence_id: &'a str,
    sequence_revision: u64,
    sequence_policy: &'a crate::model::SequenceColourPolicy,
    #[serde(skip_serializing_if = "Option::is_none")]
    hdr_graphics_mapping_revision: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    linear_composition_revision: Option<u8>,
    tone_mapping_revision: u8,
    gamut_mapping_revision: u8,
    time_us: Us,
    target: &'a str,
    display_adaptation: Option<&'a str>,
    graph_revision: u64,
    backend_precision: &'a str,
    lut_digest: Option<&'a str>,
    codec: &'a str,
}

pub fn held_source_key(
    media: &Media,
    clip: &Clip,
    selected_source: &str,
    source_us: Us,
) -> Result<String, String> {
    let interpretation =
        serde_json::to_value(effective_input(media, clip)).map_err(|error| error.to_string())?;
    let identity = SourceIdentity {
        stage: CacheStage::HeldSource,
        media_id: &media.id,
        asset_fingerprint: &media.edge_hash,
        source_revision: media.source_revision.unwrap_or_default(),
        selected_source,
        time_us: source_us,
        interpretation,
        legacy_colour: &media.colour,
    };
    digest(&identity)
}

pub fn derived_key(
    sequence: &Sequence,
    time_us: Us,
    stage: CacheStage,
    derivation: &Derivation<'_>,
) -> Result<String, String> {
    if matches!(
        stage,
        CacheStage::HeldSource | CacheStage::Thumbnail | CacheStage::AutoColor
    ) {
        return Err("source cache stages require a source identity".to_owned());
    }
    digest(&DerivedIdentity {
        stage,
        sequence_id: &sequence.id,
        sequence_revision: sequence.revision,
        sequence_policy: &sequence.colour_policy,
        hdr_graphics_mapping_revision: matches!(
            sequence.colour_policy.master(),
            Some(crate::model::ColourIntent::Pq | crate::model::ColourIntent::Hlg)
        )
        .then_some(super::mastering::HDR_GRAPHICS_MAPPING_REVISION),
        linear_composition_revision: (!sequence.colour_policy.legacy)
            .then_some(super::mastering::LINEAR_COMPOSITION_REVISION),
        tone_mapping_revision: TONE_MAPPING_REVISION,
        gamut_mapping_revision: GAMUT_MAPPING_REVISION,
        time_us,
        target: derivation.target,
        display_adaptation: derivation.display_adaptation,
        graph_revision: derivation.graph_revision,
        backend_precision: derivation.backend_precision,
        lut_digest: derivation.lut_digest,
        codec: derivation.codec,
    })
}

pub fn content_digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn digest(value: &impl Serialize) -> Result<String, String> {
    let bytes = serde_json::to_vec(value).map_err(|error| error.to_string())?;
    Ok(content_digest(&bytes))
}
