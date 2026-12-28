use framewell_core::export::call;
use serde_json::{Value, json};

fn request(hdr: bool, clips: Value, mut media: Value) -> Value {
    if let Some(sources) = media.as_array_mut() {
        for source in sources {
            let kind = source.get("kind").and_then(Value::as_str);
            if (kind.is_none() || kind == Some("video"))
                && source.get("selectedVideoTrackIndex").is_none()
            {
                source["videoTracks"] = json!([
                    {"index": 0, "mime": "video/hevc", "width": 64, "height": 64}
                ]);
                source["selectedVideoTrackIndex"] = json!(0);
            }
        }
    }
    json!({
        "op": "renderRoute",
        "project": {
            "renderer": "software",
            "activeSequenceId": "main",
            "sequences": [{"id": "main", "tracks": [{"clips": clips}]}],
            "media": media
        },
        "preset": {
            "id": "generic", "videoMime": "video/hevc", "videoBitrate": 12_000_000,
            "frameRate": {"num": 30, "den": 1}, "hdr": hdr, "shortEdge": 1080
        },
        "audioOnly": false,
        "software": false,
        "encoders": [{"name": "hardware", "formats": [19, 21, 54], "profiles": [1, 2]}]
    })
}

fn with_policy(mut request: Value, policy: Value) -> Value {
    request["project"]["sequences"][0]["colourPolicy"] = policy;
    request
}

fn hlg_and_sdr() -> Value {
    json!([
        {
            "id": "hlg", "colour": {"standard": "BT2020", "transfer": "HLG"},
            "videoTracks": [{"index": 0, "mime": "video/hevc", "width": 64, "height": 64}],
            "selectedVideoTrackIndex": 0,
            "colourEvidence": {"codec": [{"signal": {
                "primaries": 9, "transfer": 18, "matrix": 9, "fullRange": false
            }}]}
        },
        {
            "id": "sdr", "colour": {"standard": "BT709", "transfer": "SDR"},
            "videoTracks": [{"index": 0, "mime": "video/hevc", "width": 64, "height": 64}],
            "selectedVideoTrackIndex": 0,
            "colourEvidence": {"codec": [{"signal": {
                "primaries": 1, "transfer": 1, "matrix": 1, "fullRange": false
            }}]}
        }
    ])
}

#[test]
fn an_explicit_sdr_sequence_exports_natively() {
    let mut media = hlg_and_sdr();
    media[1]["frameRate"] = json!({"num": 30, "den": 1});
    let route = call(with_policy(
        request(
            false,
            json!([{"mediaId": "sdr", "speed": 0.25, "smoothRetime": true}]),
            media,
        ),
        json!({"intent": "rec709"}),
    ))
    .unwrap();
    assert!(route["compatibility"].is_null());
    assert_eq!(route["video"]["format"], 21);
    assert_eq!(route["video"]["transfer"], 3);
}

#[test]
fn selecting_a_nonfirst_video_track_uses_the_exact_source_route() {
    let media = json!([{
        "id": "sdr",
        "kind": "video",
        "colour": {"standard": "BT709", "transfer": "SDR"},
        "videoTracks": [
            {"index": 1, "mime": "video/hevc", "width": 1920, "height": 1080},
            {"index": 4, "mime": "video/avc", "width": 1280, "height": 720}
        ],
        "selectedVideoTrackIndex": 4,
        "colourEvidence": {"codec": [{"signal": {
            "primaries": 1, "transfer": 1, "matrix": 1, "fullRange": false
        }}]}
    }]);
    let route = call(with_policy(
        request(false, json!([{"mediaId": "sdr"}]), media),
        json!({"intent": "rec709"}),
    ))
    .unwrap();
    assert_eq!(route["unavailable"], false, "{}", route["problem"]);
    assert_eq!(route["renderer"], "software");
    assert_eq!(route["compatibility"], "softwareSelectedVideoTrack");
    assert!(route["checkpoint"].as_str().unwrap().contains("track=true"));
    let other = json!([{
        "id": "sdr",
        "kind": "video",
        "colour": {"standard": "BT709", "transfer": "SDR"},
        "videoTracks": [
            {"index": 1, "mime": "video/hevc", "width": 1920, "height": 1080},
            {"index": 5, "mime": "video/avc", "width": 1280, "height": 720}
        ],
        "selectedVideoTrackIndex": 5,
        "colourEvidence": {"codec": [{"signal": {
            "primaries": 1, "transfer": 1, "matrix": 1, "fullRange": false
        }}]}
    }]);
    let other_route = call(with_policy(
        request(false, json!([{"mediaId": "sdr"}]), other),
        json!({"intent": "rec709"}),
    ))
    .unwrap();
    assert_ne!(route["checkpoint"], other_route["checkpoint"]);
}

#[test]
fn a_lossy_delivery_without_a_measured_budget_is_disclosed_as_unqualified_and_not_held() {
    let mut media = hlg_and_sdr();
    media[1]["frameRate"] = json!({"num": 30, "den": 1});
    let route = call(with_policy(
        request(false, json!([{"mediaId": "sdr"}]), media),
        json!({"intent": "rec709"}),
    ))
    .unwrap();
    assert!(route["problem"].is_null());
    assert_eq!(route["renderDecision"]["lossy"]["verdict"], "unqualified");
    assert_eq!(
        route["renderDecision"]["lossy"]["disclosure"],
        "lossyAccuracyNotQualified"
    );
}

#[test]
fn an_unresolved_sequence_blocks_the_export_start() {
    let route = call(request(false, json!([{"mediaId": "sdr"}]), hlg_and_sdr())).unwrap();
    assert_eq!(route["unavailable"], true);
    assert!(route["video"].is_null());
    assert_eq!(route["problemCode"], "unresolvedTarget");
    assert_eq!(route["problem"]["field"], "colourTarget");
    assert_eq!(route["problem"]["recovery"], "chooseSequenceTarget");
}

#[test]
fn an_hdr_delivery_from_an_sdr_sequence_uses_a_named_output_transform() {
    let mut request = with_policy(
        request(true, json!([{"mediaId": "sdr"}]), hlg_and_sdr()),
        json!({"intent": "rec709"}),
    );
    request["hdrOverride"] = json!("pq");
    let route = call(request).unwrap();
    assert_eq!(route["target"]["transfer"], 16);
    assert_eq!(
        route["target"]["outputTransform"],
        "sdrMasterToDiffuseWhite203"
    );
}

#[test]
fn an_sdr_delivery_from_an_hdr_sequence_uses_a_named_output_transform() {
    let route = call(with_policy(
        request(false, json!([{"mediaId": "hlg"}]), hlg_and_sdr()),
        json!({"intent": "hlg"}),
    ))
    .unwrap();
    assert_eq!(route["target"]["transfer"], 1);
    assert_eq!(route["target"]["outputTransform"], "hdrMasterToRec709V2");
    assert!(
        route["renderDecision"]["stages"]
            .as_array()
            .is_some_and(|stages| stages
                .iter()
                .any(|stage| { stage["name"] == "hdrToSdrRec709V2" }))
    );
}

#[test]
fn managed_hdr_delivery_overrides_name_the_cross_transfer_mapping() {
    for (master, target, transfer, transform, stage) in [
        ("pq", "hlg", 18, "pqMasterToHlgV1", "pqMasterToHlgV1"),
        ("hlg", "pq", 16, "hlgMasterToPqV1", "hlgMasterToPqV1"),
    ] {
        let mut request = with_policy(
            request(true, json!([{"mediaId": "hlg"}]), hlg_and_sdr()),
            json!({"intent": master}),
        );
        request["hdrOverride"] = json!(target);
        let route = call(request).unwrap();
        assert_eq!(route["unavailable"], false);
        assert_eq!(route["target"]["transfer"], transfer);
        assert_eq!(route["target"]["outputTransform"], transform);
        assert!(
            route["renderDecision"]["stages"]
                .as_array()
                .is_some_and(|stages| stages.iter().any(|entry| entry["name"] == stage))
        );
    }
}

#[test]
fn an_hdr_delivery_from_a_legacy_sdr_sequence_uses_the_override() {
    let mut request = with_policy(
        request(true, json!([{"mediaId": "sdr"}]), hlg_and_sdr()),
        json!({"legacy": true}),
    );
    request["hdrOverride"] = json!("pq");
    let route = call(request).unwrap();
    assert_eq!(route["target"]["transfer"], 16);
    assert_eq!(
        route["target"]["outputTransform"],
        "sdrMasterToDiffuseWhite203"
    );
}

#[test]
fn audio_only_export_skips_an_unresolved_video_colour_gate() {
    let mut request = with_policy(
        request(false, json!([{"mediaId": "sdr"}]), hlg_and_sdr()),
        json!({"intent": "automatic"}),
    );
    request["audioOnly"] = json!(true);
    let route = call(request).unwrap();
    assert_eq!(route["unavailable"], false);
    assert!(route["target"].is_null());
    let admission = call(json!({
        "op": "admission",
        "presetAvailable": true,
        "timeline": {"durationUs": 1_000_000, "hasAudio": true},
        "audioOnly": true,
        "range": {"startUs": 0, "endUs": 1_000_000},
        "target": null
    }))
    .unwrap();
    assert!(admission.is_null());
}

#[test]
fn unresolved_video_colour_holds_name_the_affected_clip() {
    let route = call(with_policy(
        request(
            false,
            json!([{"id": "clip-id", "name": "Interview Take", "mediaId": "unknown"}]),
            json!([{"id": "unknown", "name": "Camera File"}]),
        ),
        json!({"intent": "rec709"}),
    ))
    .unwrap();
    assert_eq!(route["unavailable"], true);
    assert_eq!(route["problemCode"], "sourceInterpretationUnresolved");
    assert_eq!(
        route["problem"]["observed"],
        json!({"kind": "text", "value": "Interview Take"})
    );
}

#[test]
fn a_legacy_sdr_project_still_exports_without_a_target() {
    let route = call(with_policy(
        request(false, json!([{"mediaId": "sdr"}]), hlg_and_sdr()),
        json!({"legacy": true}),
    ))
    .unwrap();
    assert_eq!(route["unavailable"], false);
    assert_eq!(route["video"]["transfer"], 3);
}

#[test]
fn hdr_clips_in_an_sdr_sequence_compose_into_an_sdr_export() {
    let route = call(with_policy(
        request(
            false,
            json!([{"mediaId": "hlg"}, {"mediaId": "sdr"}]),
            hlg_and_sdr(),
        ),
        json!({"intent": "rec709"}),
    ))
    .unwrap();
    assert!(route["compatibility"].is_null());
    assert_eq!(route["video"]["transfer"], 3);
    assert_eq!(route["video"]["convertSdr"], false);
}

#[test]
fn a_main10_export_of_hdr_sources_keeps_their_transfer() {
    let route = call(with_policy(
        request(true, json!([{"mediaId": "hlg"}]), hlg_and_sdr()),
        json!({"intent": "hlg"}),
    ))
    .unwrap();
    assert_eq!(route["video"]["format"], 54);
    assert_eq!(route["video"]["transfer"], 7);
    assert_eq!(route["target"]["transfer"], 18);
    assert_eq!(route["target"]["depth"], 10);
    assert!(
        route["checkpoint"]
            .as_str()
            .unwrap()
            .contains("\"transfer\":18")
    );
}

#[test]
fn a_main10_export_composes_mixed_sources_for_an_explicit_hdr_target() {
    let route = call(with_policy(
        request(
            true,
            json!([{"mediaId": "hlg"}, {"mediaId": "sdr"}]),
            hlg_and_sdr(),
        ),
        json!({"intent": "hlg"}),
    ))
    .unwrap();
    assert_eq!(route["unavailable"], false);
    assert_eq!(route["video"]["format"], 54);
    assert_eq!(route["target"]["transfer"], 18);
}

#[test]
fn graphics_do_not_change_hdr_target_or_block_the_export() {
    let mut media = hlg_and_sdr();
    media
        .as_array_mut()
        .unwrap()
        .push(json!({"id": "still", "kind": "image"}));
    let route = call(with_policy(
        request(
            true,
            json!([
                {"mediaId": "hlg"}, {"kind": "title", "text": {}}, {"kind": "caption", "text": {}},
                {"kind": "generator"}, {"mediaId": "still"},
            ]),
            media,
        ),
        json!({"intent": "hlg"}),
    ))
    .unwrap();
    assert_eq!(route["target"]["transfer"], 18);
    assert_eq!(route["unavailable"], false);
    assert_eq!(route["video"]["format"], 54);
}

#[test]
fn an_explicit_sequence_target_is_preserved_for_mixed_sources() {
    let route = call(with_policy(
        request(
            true,
            json!([{"mediaId": "hlg"}, {"mediaId": "sdr"}]),
            hlg_and_sdr(),
        ),
        json!({"intent": "pq"}),
    ))
    .unwrap();
    assert_eq!(route["target"]["transfer"], 16);
    assert_eq!(route["unavailable"], false);
}

#[test]
fn a_legacy_match_source_hdr_preset_holds_when_the_sources_disagree() {
    let route = call(with_policy(
        request(
            true,
            json!([{"mediaId": "hlg"}, {"mediaId": "sdr"}]),
            hlg_and_sdr(),
        ),
        json!({"legacy": true}),
    ))
    .unwrap();
    assert_eq!(route["unavailable"], true);
    assert!(route["target"].is_null());
    assert_eq!(route["problemCode"], "mixedSourceTransfers");
    assert_eq!(route["problem"]["field"], "sourceTransfer");
    assert_eq!(
        route["problem"]["observed"],
        json!({"kind": "text", "value": "sdr"})
    );
}

#[test]
fn graphics_white_changes_the_checkpoint_and_keeps_the_requested_target() {
    let request = request(
        true,
        json!([{"mediaId": "hlg"}, {"kind": "title", "text": {}}]),
        hlg_and_sdr(),
    );
    let before = call(with_policy(request.clone(), json!({"intent": "hlg"}))).unwrap();
    let after = call(with_policy(
        request,
        json!({"version": 2, "intent": "hlg", "graphicsWhiteNits": 400}),
    ))
    .unwrap();
    assert!(after["problem"].is_null(), "{after}");
    assert_eq!(after["target"]["transfer"], 18);
    assert_eq!(after["target"], before["target"]);
    assert_ne!(after["checkpoint"], before["checkpoint"]);
}

#[test]
fn t15_a_policy_edit_discards_a_damaged_chunk_before_resume() {
    let request = request(
        true,
        json!([{"mediaId": "hlg"}, {"kind": "title", "text": {}}]),
        hlg_and_sdr(),
    );
    let before = call(with_policy(request.clone(), json!({"intent": "hlg"}))).unwrap();
    let after = call(with_policy(
        request,
        json!({"version": 2, "intent": "hlg", "graphicsWhiteNits": 400}),
    ))
    .unwrap();
    assert_eq!(before["problem"], Value::Null);
    assert_eq!(after["problem"], Value::Null);
    assert_ne!(after["checkpoint"], before["checkpoint"]);

    let file = json!({"bytes": 10, "sha256": "aa"});
    let stored = call(json!({
        "op": "checkpointOpen",
        "stored": null,
        "key": before["checkpoint"],
        "sources": "same-sources",
    }))
    .unwrap();
    let damaged = call(json!({
        "op": "checkpointRecord",
        "manifest": stored,
        "chunk": 0,
        "file": file.clone(),
    }))
    .unwrap();
    let failed = call(json!({
        "op": "checkpointSetLedger",
        "manifest": damaged,
        "ledger": {
            "substitutions": [{
                "clipId": "graded",
                "stage": "grade",
                "backend": "media3",
                "startUs": 0,
                "endUs": 1,
                "severity": "refused",
                "cause": "notDrawn",
                "reason": "notDrawn",
            }],
            "firstError": "notDrawn",
            "dropped": 0,
        },
    }))
    .unwrap();
    assert_eq!(
        call(json!({"op": "checkpointPublishGate", "manifest": failed})).unwrap(),
        json!("exportHeld")
    );

    let resumed = call(json!({
        "op": "checkpointOpen",
        "stored": failed,
        "key": after["checkpoint"],
        "sources": "same-sources",
    }))
    .unwrap();
    assert_eq!(
        call(json!({
            "op": "checkpointHas",
            "manifest": resumed,
            "chunk": 0,
            "file": file,
        }))
        .unwrap(),
        json!(false)
    );
}

#[test]
fn t08_hdr_masters_choose_rec709_delivery_independently_of_graphics_white() {
    for (intent, transfer, tag) in [("pq", 16, "PQ"), ("hlg", 18, "HLG")] {
        let media = json!([{
            "id":"hdr", "kind":"video", "colour":{"standard":"BT2020","transfer": tag},
            "videoTracks":[{"index":0,"mime":"video/hevc","width":64,"height":64}],
            "selectedVideoTrackIndex":0,
            "colourEvidence":{"codec":[{"signal":{"primaries":9,"transfer":transfer,"matrix":9,"fullRange":false}}]}
        }]);
        let route = call(with_policy(
            request(false, json!([{"mediaId":"hdr"}]), media),
            json!({"version":2, "intent": intent, "graphicsWhiteNits":300}),
        ))
        .unwrap();
        assert!(route["problem"].is_null(), "{route}");
        assert_eq!(route["target"]["primaries"], 1);
        assert_eq!(route["target"]["transfer"], 1);
        assert_eq!(route["target"]["matrix"], 1);
    }
}

fn two_sequences(active: &str, media: Value) -> Value {
    let mut request = request(true, json!([]), media);
    request["project"]["activeSequenceId"] = json!(active);
    request["project"]["sequences"] = json!([
        {"id": "hlg", "colourPolicy": {"intent": "hlg"}, "tracks": [{"clips": [{"mediaId": "hlg"}]}]},
        {"id": "sdr", "colourPolicy": {"intent": "rec709"}, "tracks": [{"clips": [{"mediaId": "sdr"}]}]}
    ]);
    request
}

#[test]
fn two_sequences_with_different_targets_export_their_own_routes() {
    let mut media = hlg_and_sdr();
    media[1]["frameRate"] = json!({"num": 30, "den": 1});
    let hlg = call(two_sequences("hlg", media.clone())).unwrap();
    let sdr = call(two_sequences("sdr", media.clone())).unwrap();
    let hlg_alone = call(with_policy(
        request(true, json!([{"mediaId": "hlg"}]), media.clone()),
        json!({"intent": "hlg"}),
    ))
    .unwrap();
    let sdr_alone = call(with_policy(
        request(true, json!([{"mediaId": "sdr"}]), media),
        json!({"intent": "rec709"}),
    ))
    .unwrap();
    assert_eq!(hlg["target"]["transfer"], 18);
    assert_eq!(hlg["target"], hlg_alone["target"]);
    assert_eq!(sdr["target"], sdr_alone["target"]);
    assert_ne!(sdr["target"]["transfer"], hlg["target"]["transfer"]);
}

#[test]
fn titles_and_a_display_p3_photo_leave_a_pq_master_in_the_export_route() {
    let media = json!([
        {
            "id": "pq", "kind": "video", "colour": {"standard": "BT2020", "transfer": "PQ"},
            "videoTracks": [{"index": 0, "mime": "video/hevc", "width": 64, "height": 64}],
            "selectedVideoTrackIndex": 0,
            "colourEvidence": {"codec": [{"signal": {
                "primaries": 9, "transfer": 16, "matrix": 9, "fullRange": false
            }}]}
        },
        {"id": "display_p3_photo", "kind": "image"}
    ]);
    let policy = json!({"version": 2, "intent": "pq", "graphicsWhiteNits": 203});
    let video_only = call(with_policy(
        request(true, json!([{"mediaId": "pq"}]), media.clone()),
        policy.clone(),
    ))
    .unwrap();
    let route = call(with_policy(
        request(
            true,
            json!([
                {"mediaId": "pq"},
                {"kind": "title", "text": {"content": "Title"}},
                {"mediaId": "display_p3_photo"},
            ]),
            media,
        ),
        policy,
    ))
    .unwrap();
    assert_eq!(route["unavailable"], false);
    assert!(route["problem"].is_null(), "{route}");
    assert_eq!(route["target"]["transfer"], 16);
    assert_eq!(route["target"]["primaries"], 9);
    assert_eq!(route["target"]["matrix"], 9);
    assert_eq!(route["target"]["depth"], 10);
    assert_eq!(route["video"]["format"], 54);
    assert_eq!(route["video"]["transfer"], 6);
    assert_eq!(route["video"]["convertSdr"], false);
    assert_eq!(route["target"], video_only["target"]);
    assert_eq!(route["video"], video_only["video"]);
}

#[test]
fn an_uninspectable_host_still_path_does_not_hold_hdr_export() {
    let media = json!([{
        "id": "still", "kind": "image", "uri": "/no/such/framewell-still.png"
    }]);
    let route = call(with_policy(
        request(true, json!([{"mediaId": "still"}]), media),
        json!({"intent": "pq"}),
    ))
    .unwrap();
    assert_eq!(route["unavailable"], false, "{route}");
    assert!(route["problem"].is_null(), "{route}");
}

#[test]
fn persisted_unsupported_still_evidence_holds_hdr_export() {
    let media = json!([{
        "id": "still", "kind": "image", "uri": "content://photos/1",
        "stillEvidence": {
            "format": "jpeg", "profile": "unsupported", "profileDetail": "unsupported ICC",
            "orientation": 1, "gainMap": false, "dynamicMetadata": false,
            "hdrUnscanned": false, "alpha": false
        }
    }]);
    let route = call(with_policy(
        request(true, json!([{"mediaId": "still"}]), media),
        json!({"intent": "pq"}),
    ))
    .unwrap();
    assert_eq!(route["problemCode"], "stillHdrLimitation");
    assert_eq!(route["unavailable"], true);
}
