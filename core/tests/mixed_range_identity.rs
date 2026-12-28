use framewell_core::interpretation::call as interpretation_call;
use framewell_core::model::{
    Clip, ColourIntent, ColourSignal, ColourStandard, ColourTags, ColourTransfer, InputOverride,
    Media, Sequence, SequenceColourPolicy,
};
use framewell_core::render::cache_identity::{
    CacheStage, Derivation, content_digest, decoded_source_key, derived_key, held_source_key,
};
use framewell_core::render::fault::Intent;
use framewell_core::render::reference_frame::{
    CompareRequest, Diagnostic, DiagnosticRequest, FrameIdentity, compare, diagnostics,
};
use serde_json::json;

fn source() -> (Media, Clip) {
    (
        Media {
            id: "shared-media".into(),
            uri: "content://source".into(),
            edge_hash: "fingerprint-a".into(),
            source_revision: Some(7),
            colour: Some(ColourTags {
                standard: ColourStandard::Bt2020,
                transfer: ColourTransfer::Pq,
            }),
            ..Media::default()
        },
        Clip {
            id: "shared-clip".into(),
            ..Clip::default()
        },
    )
}

fn derivation<'a>(target: &'a str, graph_revision: u64, precision: &'a str) -> Derivation<'a> {
    Derivation {
        target,
        display_adaptation: None,
        graph_revision,
        backend_precision: precision,
        lut_digest: None,
        codec: "avc-high-8",
    }
}

fn sequence(id: &str, intent: ColourIntent) -> Sequence {
    Sequence {
        id: id.into(),
        colour_policy: SequenceColourPolicy {
            intent,
            ..SequenceColourPolicy::default()
        },
        ..Sequence::default()
    }
}

#[test]
fn m10_held_frame_identity_changes_with_source_revision_interpretation_location_and_time() {
    let (media, clip) = source();
    let original =
        held_source_key(&media, &clip, &media.uri, 2_000_000, "f16").expect("source key");
    let at_another_time =
        held_source_key(&media, &clip, &media.uri, 2_000_001, "f16").expect("time key");
    let proxy =
        held_source_key(&media, &clip, "/cache/proxy.mp4", 2_000_000, "f16").expect("proxy key");
    let mut revised = media.clone();
    revised.source_revision = Some(8);
    let revision =
        held_source_key(&revised, &clip, &revised.uri, 2_000_000, "f16").expect("revision key");
    let mut interpreted = clip.clone();
    interpreted.input_override = Some(InputOverride {
        signal: ColourSignal {
            primaries: Some(1),
            transfer: Some(1),
            matrix: Some(1),
            full_range: Some(false),
        },
    });
    let interpretation = held_source_key(&media, &interpreted, &media.uri, 2_000_000, "f16")
        .expect("interpretation key");
    assert_ne!(original, at_another_time);
    assert_ne!(original, proxy);
    assert_ne!(original, revision);
    assert_ne!(original, interpretation);
}

#[test]
fn m11_shared_source_identity_is_target_independent_and_derived_cache_is_target_specific() {
    let (media, clip) = source();
    let source_in_pq = held_source_key(&media, &clip, &media.uri, 0, "f16").expect("source key");
    let source_in_sdr = held_source_key(&media, &clip, &media.uri, 0, "f16").expect("source key");
    assert_eq!(source_in_pq, source_in_sdr);
    let pq = sequence("pq-sequence", ColourIntent::Pq);
    let sdr = sequence("sdr-sequence", ColourIntent::Rec709);
    let pq_key = derived_key(&pq, 0, CacheStage::Program, &derivation("pq", 1, "f16"))
        .expect("PQ derivative key");
    let sdr_key = derived_key(
        &sdr,
        0,
        CacheStage::Program,
        &derivation("rec709", 1, "f16"),
    )
    .expect("SDR derivative key");
    assert_ne!(pq_key, sdr_key);
    assert!(derived_key(&pq, 0, CacheStage::AutoColor, &derivation("pq", 1, "f16")).is_err());
}

#[test]
fn a_shared_asset_with_different_interpretations_gets_different_decoded_keys() {
    let (media, clip) = source();
    let mut sdr_clip = clip.clone();
    sdr_clip.input_override = Some(InputOverride {
        signal: ColourSignal {
            primaries: Some(1),
            transfer: Some(1),
            matrix: Some(1),
            full_range: Some(false),
        },
    });
    let key = |stage: CacheStage, clip: &Clip| {
        decoded_source_key(stage, &media, Some(clip), 0).expect("decoded source key")
    };
    assert_eq!(
        key(CacheStage::Thumbnail, &clip),
        key(CacheStage::Thumbnail, &clip.clone())
    );
    assert_ne!(
        key(CacheStage::Thumbnail, &clip),
        key(CacheStage::Thumbnail, &sdr_clip)
    );
    assert_ne!(
        key(CacheStage::Waveform, &clip),
        key(CacheStage::Waveform, &sdr_clip)
    );
}

#[test]
fn selecting_a_different_source_track_changes_the_decoded_source_key() {
    let (media, clip) = source();
    let first = decoded_source_key(CacheStage::Thumbnail, &media, Some(&clip), 0)
        .expect("first source key");
    let second_track = Media {
        video_tracks: vec![
            framewell_core::model::VideoTrack {
                index: 0,
                mime: "video/avc".into(),
                ..framewell_core::model::VideoTrack::default()
            },
            framewell_core::model::VideoTrack {
                index: 3,
                mime: "video/hevc".into(),
                ..framewell_core::model::VideoTrack::default()
            },
        ],
        selected_video_track_index: Some(3),
        ..media
    };
    let second = decoded_source_key(CacheStage::Thumbnail, &second_track, Some(&clip), 0)
        .expect("second source key");
    assert_ne!(first, second);
}

#[test]
fn m13_program_identity_is_deterministic_for_the_same_time_and_changes_at_dependency_boundaries() {
    let sequence = sequence("main", ColourIntent::Pq);
    let base = derivation("pq", 4, "f16");
    let key = derived_key(&sequence, 900_000, CacheStage::Program, &base).expect("program key");
    assert_eq!(
        key,
        derived_key(&sequence, 900_000, CacheStage::Program, &base).expect("same program key")
    );
    assert_ne!(
        key,
        derived_key(
            &sequence,
            900_000,
            CacheStage::Program,
            &derivation("pq", 5, "f16")
        )
        .expect("new graph key")
    );
    let monitor = Derivation {
        display_adaptation: Some("hdr"),
        ..derivation("pq", 4, "f16")
    };
    assert_ne!(
        key,
        derived_key(&sequence, 900_000, CacheStage::Monitor, &monitor).expect("monitor key")
    );
    assert_ne!(
        key,
        derived_key(&sequence, 900_001, CacheStage::Program, &base).expect("time key")
    );
}

#[test]
fn m16_derived_identity_changes_when_lut_contents_or_codec_configuration_change() {
    let sequence = sequence("main", ColourIntent::Pq);
    let key = |lut: Option<&str>, codec: &str| {
        let derived = Derivation {
            lut_digest: lut,
            codec,
            ..derivation("pq", 4, "f16")
        };
        derived_key(&sequence, 0, CacheStage::Program, &derived).expect("program key")
    };
    let first_lut = content_digest(b"LUT_3D_SIZE 2\n0 0 0\n1 0 0\n");
    let replaced_lut = content_digest(b"LUT_3D_SIZE 2\n0 0 1\n1 0 0\n");
    let without_lut = key(None, "avc-high-8");
    let with_first = key(Some(first_lut.as_str()), "avc-high-8");
    assert_ne!(without_lut, with_first);
    assert_ne!(with_first, key(Some(replaced_lut.as_str()), "avc-high-8"));
    assert_ne!(with_first, key(Some(first_lut.as_str()), "hevc-main10"));
}

#[test]
fn m14_dynamic_metadata_is_reported_as_unsupported_without_an_hdr_support_claim() {
    let report = interpretation_call(json!({
        "op": "inspectInput",
        "media": {
            "id": "dynamic",
            "colourEvidence": {
                "container": [{"dynamicMetadata": true}]
            }
        },
        "clip": {}
    }))
    .expect("input report is available");
    assert_eq!(report["dynamicMetadataUnsupported"], true);

    let payload = b"http://ns.adobe.com/xap/1.0/\0<x:xmpmeta st2094/>";
    let mut bytes = vec![0xFF, 0xD8, 0xFF, 0xE1];
    bytes.extend(((payload.len() + 2) as u16).to_be_bytes());
    bytes.extend(payload);
    let still = framewell_core::color::still::inspect(&bytes);
    let interpretation = framewell_core::color::still::interpret(&still);
    assert!(still.dynamic_metadata);
    assert!(interpretation.base_layer);
    assert_eq!(
        framewell_core::color::still::hdr_limitation(&still),
        Some("its dynamic HDR metadata is not decoded")
    );
}

fn reference(target: &str, adaptation: &str, zoom: &str, time_us: i64) -> FrameIdentity {
    FrameIdentity {
        id: format!("main:3:{time_us}"),
        sequence_id: "main".into(),
        sequence_revision: 3,
        time_us,
        target: target.into(),
        display_adaptation: adaptation.into(),
        zoom: zoom.into(),
    }
}

#[test]
fn m15_reference_comparison_requires_matching_target_display_and_zoom_and_diagnostics_stop_at_export()
 {
    let pinned = reference("pq", "sdr-simulation", "fit", 1_000_000);
    let current = reference("pq", "sdr-simulation", "fit", 2_000_000);
    let split = compare(CompareRequest {
        reference: pinned.clone(),
        current: current.clone(),
        divider: 0.5,
        intent: Intent::Interactive,
    })
    .expect("matching frames compare");
    assert_eq!(split.reference, pinned);
    assert_eq!(split.current, current);
    assert!(
        compare(CompareRequest {
            reference: split.reference.clone(),
            current: reference("hlg", "sdr-simulation", "fit", 2_000_000),
            divider: 0.5,
            intent: Intent::Interactive,
        })
        .is_err()
    );
    assert!(
        compare(CompareRequest {
            reference: split.reference.clone(),
            current: reference("pq", "hdr-preview", "fit", 2_000_000),
            divider: 0.5,
            intent: Intent::Interactive,
        })
        .is_err()
    );
    assert!(
        compare(CompareRequest {
            reference: split.reference.clone(),
            current: reference("pq", "sdr-simulation", "fill", 2_000_000),
            divider: 0.5,
            intent: Intent::Interactive,
        })
        .is_err()
    );
    let requested = vec![
        Diagnostic::FalseColor,
        Diagnostic::Zebras,
        Diagnostic::GamutWarnings,
    ];
    assert_eq!(
        diagnostics(DiagnosticRequest {
            intent: Intent::Diagnostic,
            diagnostics: requested.clone(),
        }),
        requested
    );
    assert!(
        diagnostics(DiagnosticRequest {
            intent: Intent::Export,
            diagnostics: vec![Diagnostic::FalseColor, Diagnostic::GamutWarnings],
        })
        .is_empty()
    );
}

#[test]
fn sequence_master_changes_return_the_delivery_presets_whose_target_changes() {
    let impacts = interpretation_call(json!({
        "op": "masterChangeImpact",
        "from": "rec709",
        "to": "pq"
    }))
    .expect("preset impacts are available");
    let rows = impacts.as_array().expect("impact list");
    assert!(rows.iter().any(|row| {
        row["presetId"]
            .as_str()
            .is_some_and(|id| id.starts_with("hevc-") && id.ends_with("-hdr10"))
            && row["fromTarget"].is_null()
            && row["toTarget"] == "pq"
    }));
    assert!(!rows.iter().any(|row| {
        row["presetId"]
            .as_str()
            .is_some_and(|id| id.starts_with("h264-") && id.ends_with("-hdr10"))
    }));
}

#[test]
fn sequence_preset_impacts_resolve_automatic_against_timeline_order() {
    let impacts = interpretation_call(json!({
        "op": "sequenceMasterChangeImpact",
        "sequenceId": "main",
        "intent": "automatic",
        "project": {
            "activeSequenceId": "main",
            "media": [{
                "id": "hlg",
                "durationUs": 10000000,
                "colourEvidence": {
                    "container": [{
                        "signal": {"primaries": 9, "transfer": 18, "matrix": 9, "fullRange": false}
                    }]
                }
            }],
            "sequences": [{
                "id": "main",
                "colourPolicy": {"intent": "pq"},
                "tracks": [{
                    "kind": "video",
                    "clips": [{"id": "first", "mediaId": "hlg", "startUs": 0, "durationUs": 1000000}]
                }]
            }]
        }
    }))
    .expect("sequence preset impacts are available");
    assert!(
        impacts
            .as_array()
            .expect("impact list")
            .iter()
            .any(|row| { row["fromTarget"] == "pq" && row["toTarget"] == "hlg" })
    );
}
