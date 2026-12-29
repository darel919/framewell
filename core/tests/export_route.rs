use framewell_core::export::call;
use serde_json::{Value, json};
use std::sync::OnceLock;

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

fn passing_open_gl_probe() {
    static PROBE: OnceLock<()> = OnceLock::new();
    PROBE.get_or_init(|| {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system time after Unix epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "framewell-export-route-probe-{}-{nonce}.json",
            std::process::id()
        ));
        let path = path.to_string_lossy().into_owned();
        let build = json!({
            "versionCode": 1,
            "fingerprint": format!("media3-route-host-{nonce}")
        });
        let advance = |reply: Value| {
            framewell_core::render::requests::call(json!({
                "op": "advanceProbe",
                "path": path.clone(),
                "build": build.clone(),
                "reply": reply
            }))
            .expect("advance the host renderer probe")
        };
        assert_eq!(advance(Value::Null), json!("identify"));
        assert_eq!(advance(json!({"gpu": [1, 2, 3, 4]})), json!("vulkan"));
        assert_eq!(advance(json!({})), json!("openGlEs"));
        assert_eq!(advance(json!({})), Value::Null);
        std::fs::remove_file(path).expect("remove host renderer probe record");
    });
}

#[test]
fn media3_compatibility_holds_for_hdr_input_and_transform_routes_need_a_native_encoder() {
    passing_open_gl_probe();
    let cases = [
        (
            json!({"intent": "rec709"}),
            json!([{"mediaId": "hlg"}]),
            Value::Null,
            "hdr contributor",
            "media3ColourApproximation",
            "colourTransform",
            "media3Approximate",
        ),
        (
            json!({"intent": "pq"}),
            json!([{"mediaId": "sdr"}]),
            json!("hdrMasterToRec709V2"),
            "managed output transform without a native encoder format",
            "noEncoderForProfile",
            "encoder",
            "unsupported",
        ),
    ];
    for (policy, clips, output_transform, reason, problem, field, observed) in cases {
        let mut request = with_policy(request(false, clips, hlg_and_sdr()), policy);
        request["project"]["renderer"] = json!("openGlEs");
        request["encoders"] = json!([{"name": "profile-only", "formats": [], "profiles": [1]}]);
        let route = call(request).unwrap();
        assert_eq!(route["problemCode"], problem, "{reason}: {route}");
        assert_eq!(
            route["target"]["outputTransform"], output_transform,
            "{reason}: {route}"
        );
        assert_eq!(route["problem"]["field"], field, "{reason}: {route}");
        assert_eq!(
            route["problem"]["observed"]["value"], observed,
            "{reason}: {route}"
        );
    }
}

#[test]
fn an_sdr_media3_compatibility_route_reports_its_actual_compositor() {
    passing_open_gl_probe();
    let mut request = with_policy(
        request(false, json!([{"mediaId": "sdr"}]), hlg_and_sdr()),
        json!({"intent": "rec709"}),
    );
    request["project"]["renderer"] = json!("openGlEs");
    request["encoders"] = json!([{"name": "profile-only", "formats": [], "profiles": [1]}]);
    let route = call(request).unwrap();
    assert_eq!(route["compatibility"], "noEncoderForProfile", "{route}");
    assert_eq!(route["video"], Value::Null);
    assert_eq!(route["renderDecision"]["requestedBackend"], "openGlEs");
    assert_eq!(route["renderDecision"]["backend"], "media3");
    assert_eq!(
        route["renderDecision"]["stages"][0]["owner"],
        "media3 transformer"
    );
    assert_eq!(
        route["renderDecision"]["stages"][1]["owner"],
        "media3 transformer"
    );
    assert_eq!(
        route["renderDecision"]["precision"]["intermediate"],
        "media3-managed, format unverified"
    );
}

#[test]
fn a_held_software_route_is_not_reported_as_media3_compatibility() {
    passing_open_gl_probe();
    let media = json!([{
        "id": "sdr",
        "kind": "video",
        "colour": {"standard": "BT709", "transfer": "SDR"},
        "videoTracks": [
            {"index": 1, "mime": "video/hevc", "width": 64, "height": 64},
            {"index": 4, "mime": "video/avc", "width": 64, "height": 64}
        ],
        "selectedVideoTrackIndex": 4,
        "colourEvidence": {"codec": [{"signal": {
            "primaries": 1, "transfer": 1, "matrix": 1, "fullRange": false
        }}]}
    }]);
    let mut request = with_policy(
        request(false, json!([{"mediaId": "sdr"}]), media),
        json!({"intent": "rec709"}),
    );
    request["project"]["renderer"] = json!("openGlEs");
    request["encoders"] = json!([{"name": "profile-only", "formats": [], "profiles": [1]}]);
    let route = call(request).unwrap();
    assert_eq!(route["problemCode"], "noEncoderForProfile", "{route}");
    assert_eq!(route["compatibility"], "softwareSelectedVideoTrack");
    assert_eq!(route["unavailable"], true);
    assert_eq!(route["renderDecision"]["backend"], "unavailable");
    assert_eq!(route["renderDecision"]["stages"][0]["owner"], "not run");
    assert_eq!(route["renderDecision"]["stages"][1]["owner"], "not run");
    assert!(route["renderDecision"]["precision"].is_null());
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
fn an_hdr_delivery_from_an_sdr_sequence_executes_its_output_transform() {
    let mut request = with_policy(
        request(true, json!([{"mediaId": "sdr"}]), hlg_and_sdr()),
        json!({"intent": "rec709"}),
    );
    request["hdrOverride"] = json!("pq");
    let route = call(request).unwrap();
    assert_transform_route(
        &route,
        16,
        "sdrMasterToDiffuseWhite203",
        "sdrToDiffuseWhite203",
    );
}

#[test]
fn an_sdr_delivery_from_an_hdr_sequence_forces_software_and_executes_its_transform() {
    passing_open_gl_probe();
    let mut request = with_policy(
        request(false, json!([{"mediaId": "hlg"}]), hlg_and_sdr()),
        json!({"intent": "hlg"}),
    );
    request["project"]["renderer"] = json!("openGlEs");
    let route = call(request).unwrap();
    assert_transform_route(&route, 1, "hdrMasterToRec709V2", "hdrToSdrRec709V2");
}

#[test]
fn managed_hdr_delivery_overrides_execute_cross_transfer_mappings() {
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
        assert_transform_route(&route, transfer, transform, stage);
    }
}

fn assert_transform_route(route: &Value, transfer: u64, transform: &str, stage: &str) {
    assert_eq!(route["unavailable"], false, "{route}");
    assert!(route["problem"].is_null(), "{route}");
    assert_eq!(route["target"]["transfer"], transfer, "{route}");
    assert_eq!(route["target"]["outputTransform"], transform, "{route}");
    assert_eq!(route["renderer"], "software", "{route}");
    assert_eq!(route["video"]["renderer"], "software", "{route}");
    assert_eq!(route["renderDecision"]["backend"], "software", "{route}");
    assert_eq!(
        route["renderDecision"]["precision"]["intermediate"],
        "float32"
    );
    assert_eq!(
        route["renderDecision"]["precision"]["encodedBits"],
        route["target"]["depth"]
    );
    let stages = route["renderDecision"]["stages"]
        .as_array()
        .expect("render stages");
    let transform_position = stages
        .iter()
        .position(|item| item["name"] == stage)
        .expect("selected transform stage");
    let encode_position = stages
        .iter()
        .position(|item| item["name"] == "encode")
        .expect("encoder stage");
    assert!(transform_position < encode_position, "{stages:?}");
    assert_eq!(stages[transform_position]["owner"], "core color mastering");
    assert_eq!(stages[encode_position]["owner"], "ndk encoder");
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

#[test]
fn persisted_still_inspection_failure_holds_hdr_export() {
    let media = json!([{
        "id": "still", "kind": "image", "uri": "content://photos/1",
        "stillEvidence": {"inspectionFailed": true}
    }]);
    let route = call(with_policy(
        request(true, json!([{"mediaId": "still"}]), media),
        json!({"intent": "pq"}),
    ))
    .unwrap();
    assert_eq!(route["problemCode"], "stillHdrLimitation");
    assert_eq!(route["unavailable"], true);
}
