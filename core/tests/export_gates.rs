use framewell_core::export::call;
use framewell_core::render::requests::call as render_call;
use serde_json::{Value, json};

fn observed_grade_fault() -> Value {
    let verdict = render_call(json!({
        "op": "media3Observe",
        "clip": {"id": "graded", "color": {"saturation": 0.5}},
        "intent": "export", "effects": true, "timeUs": 0,
        "draw": "geometryOnly", "failures": ["clipVisual"], "maskBound": true,
    }))
    .unwrap();
    assert!(verdict["halt"].is_string());
    verdict["ledger"].clone()
}

fn delivery_target() -> Value {
    json!({
        "container": "mp4", "mime": "video/hevc", "primaries": 9, "transfer": 16,
        "matrix": 9, "fullRange": false, "depth": 10, "subsampling": 1, "profile": 2,
        "androidProfile": 2, "requireContainerColour": true, "metadataPolicy": "omitUnverified",
        "peakNits": 1000, "intent": "finalExport",
    })
}

fn pq_segment() -> Value {
    json!({
        "width": 1080, "height": 1920, "standard": 6, "transfer": 6, "range": 2,
        "profile": 2, "config": [[1, 2, 3], [4], []]
    })
}

fn checkpoint_manifest(ledger: Option<Value>) -> String {
    let stored =
        call(json!({"op": "checkpointOpen", "stored": null, "key": "key", "sources": "src"}))
            .unwrap();
    let manifest = stored.as_str().unwrap().to_owned();
    match ledger {
        Some(ledger) => {
            call(json!({"op": "checkpointSetLedger", "manifest": manifest, "ledger": ledger}))
                .unwrap()
                .as_str()
                .unwrap()
                .to_owned()
        }
        None => manifest,
    }
}

fn refused_ledger() -> Value {
    json!({
        "substitutions": [{
            "clipId": "graded", "stage": "grade", "backend": "media3", "startUs": 0,
            "endUs": 2_000_000, "severity": "refused", "cause": "notDrawn",
            "reason": "grade was scheduled but not drawn"
        }],
        "firstError": "grade was scheduled but not drawn",
        "dropped": 0
    })
}

#[test]
fn a_graded_clip_on_the_media3_route_is_held_because_its_stages_are_not_observed() {
    let refusals = call(json!({
        "op": "deliveryFaults",
        "ledger": observed_grade_fault(),
        "range": {"startUs": 0, "endUs": 2_000_000},
    }))
    .unwrap();
    assert_eq!(refusals[0]["stage"], "grade");
    assert_eq!(refusals[0]["severity"], "refused");
    assert_eq!(refusals[0]["backend"], "media3");
}

#[test]
fn a_clip_outside_the_exported_range_does_not_hold_the_job() {
    let refusals = call(json!({
        "op": "deliveryFaults",
        "ledger": observed_grade_fault(),
        "range": {"startUs": 1, "endUs": 3_000_000},
    }))
    .unwrap();
    assert_eq!(refusals, json!([]));
}

#[test]
fn a_recorded_refusal_survives_checkpoint_storage_and_blocks_publication() {
    let manifest = checkpoint_manifest(Some(refused_ledger()));
    let stored = call(json!({"op": "checkpointLedger", "manifest": manifest.clone()})).unwrap();
    assert_eq!(stored["substitutions"][0]["stage"], "grade");

    let gate = call(json!({"op": "checkpointPublishGate", "manifest": manifest})).unwrap();
    assert!(gate.as_str().unwrap().contains("Export held"));
}

#[test]
fn a_clean_ledger_leaves_publication_open() {
    let manifest = checkpoint_manifest(None);
    let gate = call(json!({"op": "checkpointPublishGate", "manifest": manifest})).unwrap();
    assert_eq!(gate, Value::Null);
}

#[test]
fn a_video_job_without_a_resolved_target_is_not_admitted() {
    let admission = |audio_only: bool, target: Value| {
        call(json!({
            "op": "admission", "presetAvailable": true,
            "timeline": {"durationUs": 2_000_000, "hasAudio": true},
            "audioOnly": audio_only, "range": {"startUs": 0, "endUs": 2_000_000},
            "target": target,
        }))
        .unwrap()
    };
    assert_eq!(admission(false, Value::Null), json!("targetUnresolved"));
    assert_eq!(admission(false, delivery_target()), Value::Null);
    assert_eq!(admission(true, Value::Null), Value::Null);
}

#[test]
fn missing_android_duplicates_are_left_to_authoritative_final_inspection() {
    let mut platform = pq_segment();
    platform["standard"] = Value::Null;
    let result = call(json!({
        "op": "segmentFormats", "segments": [platform, pq_segment()], "target": delivery_target(),
    }))
    .unwrap();
    assert_eq!(result, Value::Null);
}

#[test]
fn a_later_segment_with_another_transfer_is_rejected_with_its_segment_number() {
    let mut hlg = pq_segment();
    hlg["transfer"] = json!(7);
    let message = call(json!({
        "op": "segmentFormats", "segments": [pq_segment(), pq_segment(), hlg],
        "target": delivery_target(),
    }))
    .unwrap();
    let text = message.as_str().unwrap();
    assert!(text.contains("transfer"), "{text}");
    assert!(text.contains("segment 3"), "{text}");
}

#[test]
fn segments_that_match_the_target_and_each_other_pass() {
    let segments = json!([pq_segment(), pq_segment()]);
    let result = call(json!({
        "op": "segmentFormats", "segments": segments, "target": delivery_target(),
    }))
    .unwrap();
    assert_eq!(result, Value::Null);
}

#[test]
fn a_segment_with_a_different_coded_configuration_is_rejected() {
    let mut changed = pq_segment();
    changed["config"] = json!([[9, 9]]);
    let message = call(json!({
        "op": "segmentFormats", "segments": [pq_segment(), changed], "target": null,
    }))
    .unwrap();
    assert!(message.as_str().unwrap().contains("config"));
}
