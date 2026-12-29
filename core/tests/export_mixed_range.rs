use framewell_core::export::call;
use serde_json::{Value, json};
use std::path::PathBuf;

fn media() -> Value {
    json!([
        {"id": "sdr", "kind": "video", "uri": "sdr.mp4",
            "videoTracks": [{"index": 0, "mime": "video/avc", "width": 64, "height": 64}],
            "selectedVideoTrackIndex": 0,
            "colour": {"standard": "BT709", "transfer": "SDR"},
            "colourEvidence": {"codec": [{"signal": {
                "primaries": 1, "transfer": 1, "matrix": 1, "fullRange": false
            }}]}},
        {"id": "hlg", "kind": "video", "uri": "hlg.mp4",
            "videoTracks": [{"index": 0, "mime": "video/avc", "width": 64, "height": 64}],
            "selectedVideoTrackIndex": 0,
            "colour": {"standard": "BT2020", "transfer": "HLG"},
            "colourEvidence": {"codec": [{"signal": {
                "primaries": 9, "transfer": 18, "matrix": 9, "fullRange": false
            }}]}}
    ])
}

fn request(preset_hdr: bool, intent: &str, clips: Value, media: Value) -> Value {
    json!({
        "op": "renderRoute",
        "project": {
            "renderer": "software",
            "activeSequenceId": "main",
            "sequences": [{"id": "main", "colourPolicy": {"intent": intent},
                "tracks": [{"clips": clips}]}],
            "media": media
        },
        "preset": {
            "id": "generic", "videoMime": "video/hevc", "videoBitrate": 12_000_000,
            "frameRate": {"num": 30, "den": 1}, "hdr": preset_hdr, "shortEdge": 1080
        },
        "audioOnly": false,
        "software": false,
        "encoders": [{"name": "hardware", "formats": [19, 21, 54], "profiles": [1, 2]}]
    })
}

fn with_range(mut request: Value, start_us: i64, end_us: i64) -> Value {
    request["range"] = json!({"startUs": start_us, "endUs": end_us});
    request
}

#[test]
fn an_off_range_clip_with_a_missing_conversion_lut_does_not_hold_the_range() {
    let clips = json!([
        {"mediaId": "sdr", "startUs": 0, "durationUs": 1_000_000},
        {"mediaId": "sdr", "startUs": 2_000_000, "durationUs": 1_000_000,
            "lutKind": "conversion", "lutPath": "/nonexistent/framewell/missing.cube"}
    ]);
    let in_range = call(with_range(
        request(false, "rec709", clips.clone(), media()),
        0,
        1_000_000,
    ))
    .unwrap();
    assert_eq!(in_range["unavailable"], false);
    let whole = call(request(false, "rec709", clips, media())).unwrap();
    assert_eq!(whole["unavailable"], true);
    assert_eq!(whole["problemCode"], "lutRecordInvalid");
    assert_eq!(whole["problem"]["field"], "lutRecord");
    assert_eq!(whole["problem"]["reason"], "failed");
}

#[test]
fn an_hdr_clip_outside_the_requested_range_does_not_turn_an_sdr_range_into_a_composed_one() {
    let clips = json!([
        {"mediaId": "sdr", "startUs": 0, "durationUs": 1_000_000},
        {"mediaId": "hlg", "startUs": 2_000_000, "durationUs": 1_000_000}
    ]);
    let route = call(with_range(
        request(false, "rec709", clips, media()),
        0,
        1_000_000,
    ))
    .unwrap();
    assert_eq!(route["unavailable"], false);
    assert!(route["compatibility"].is_null());
    assert_eq!(route["video"]["transfer"], 3);
}

#[test]
fn an_sdr_sequence_refuses_an_hdr_delivery_without_a_named_output_transform() {
    let route = call(request(
        true,
        "rec709",
        json!([{"mediaId": "sdr"}]),
        media(),
    ))
    .unwrap();
    assert_eq!(route["unavailable"], true);
    assert_eq!(route["problemCode"], "sdrOverrideRequired");
    assert_eq!(route["problem"]["field"], "hdrOutputTransform");
    assert_eq!(
        route["problem"]["expected"],
        json!({"kind": "code", "value": "explicitTransform"})
    );
}

#[test]
fn an_explicit_hdr_override_on_an_sdr_sequence_names_its_output_transform() {
    let mut request = request(true, "rec709", json!([{"mediaId": "sdr"}]), media());
    request["hdrOverride"] = json!("hlg");
    let route = call(request).unwrap();
    assert_eq!(route["unavailable"], false);
    assert_eq!(route["target"]["transfer"], 18);
    assert_eq!(
        route["target"]["outputTransform"],
        "sdrMasterToDiffuseWhite203"
    );
    assert_eq!(route["video"]["format"], 54);
}

#[test]
fn an_ultra_hdr_still_is_named_and_held_for_an_hdr_delivery() {
    let path: PathBuf = std::env::temp_dir().join("framewell-p1a-gain-map-test.jpg");
    let payload = b"http://ns.adobe.com/xap/1.0/\0<x:xmpmeta hdrgm:Version=\"1.0\"/>";
    let mut bytes = vec![0xFF, 0xD8, 0xFF, 0xE1];
    bytes.extend(((payload.len() + 2) as u16).to_be_bytes());
    bytes.extend(payload);
    bytes.extend([0xFF, 0xDA, 0x00, 0x02]);
    std::fs::write(&path, &bytes).unwrap();
    let still = json!([{"id": "photo", "kind": "image", "name": "Photo.jpg",
        "uri": path.to_string_lossy()}]);
    let clips = json!([{"mediaId": "hlg"}, {"mediaId": "photo"}]);
    let mut media = media();
    media
        .as_array_mut()
        .unwrap()
        .extend(still.as_array().unwrap().clone());
    let route = call(request(true, "pq", clips, media)).unwrap();
    let still = framewell_core::color::still::inspect_path(&path.to_string_lossy())
        .expect("inspect the HDR still fixture");
    std::fs::remove_file(&path).ok();
    assert!(still.gain_map);
    assert_eq!(route["unavailable"], true);
    assert_eq!(route["problemCode"], "stillHdrLimitation");
    assert_eq!(route["problem"]["field"], "stillHdr");
    assert_eq!(route["problem"]["reason"], "unsupported");
    assert_eq!(
        route["problem"]["observed"],
        json!({"kind": "text", "value": "Photo.jpg"})
    );
}
