use framewell_core::export::call;
use serde_json::{Value, json};

fn ask(request: Value) -> Value {
    call(request).expect("the export request is well formed")
}

fn resolve(id: &str) -> Value {
    ask(json!({ "op": "presetResolve", "id": id }))
}

fn custom(text: &str, encoder_accepts: Option<bool>) -> Value {
    ask(json!({
        "op": "customCheck",
        "text": text,
        "sourceWidth": 1920,
        "sourceHeight": 1080,
        "encoderAccepts": encoder_accepts,
    }))
}

#[test]
fn delivery_and_archive_presets_resolve_to_their_resolution_and_frame_rate() {
    let reels = resolve("instagram-reels-v1-1440p-60");
    assert_eq!(reels["shortEdge"], 1440);
    assert_eq!(reels["frameRate"], json!({ "num": 60, "den": 1 }));
    assert_eq!(reels["delivery"], "instagram-reels-v1");

    let archive = resolve("hevc-4k-30");
    assert_eq!(archive["kind"], "generic");
    assert_eq!(archive["codec"], "hevc");
    assert_eq!(archive["shortEdge"], 2160);
    assert_eq!(archive["frameRate"], json!({ "num": 30, "den": 1 }));
    assert_eq!(archive["videoMime"], "video/hevc");
}

#[test]
fn unknown_preset_id_resolves_to_nothing() {
    assert!(resolve("instagram-reels-v1-2160p-30").is_null());
}

#[test]
fn custom_size_waits_for_the_encoder_before_it_is_valid() {
    let probe = custom("1080", None);
    assert_eq!(probe["status"], "probe");
    assert_eq!(probe["preset"]["id"], "custom-h264-1080-30");

    assert_eq!(custom("1080", Some(true))["status"], "valid");
    assert_eq!(
        custom("1080", Some(false))["problem"]["kind"],
        "encoderRefuses"
    );
}

#[test]
fn odd_custom_size_is_rejected_before_any_encoder_probe() {
    let odd = custom("1081", None);
    assert_eq!(odd["status"], "invalid");
    assert_eq!(odd["problem"]["kind"], "notEven");
}
