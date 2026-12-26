use framewell_core::export::call;
use serde_json::{Value, json};

fn request(hdr: bool, clips: Value, media: Value) -> Value {
    json!({
        "op": "renderRoute",
        "project": {
            "renderer": "software",
            "activeSequenceId": "main",
            "sequences": [{"id": "main", "tracks": [{"clips": clips}]}],
            "media": media
        },
        "hdr": hdr,
        "audioOnly": false,
        "software": false,
        "encoders": [{"name": "hardware", "formats": [19, 21, 54]}]
    })
}

fn hlg_and_sdr() -> Value {
    json!([
        {"id": "hlg", "colour": {"standard": "BT2020", "transfer": "HLG"}},
        {"id": "sdr", "colour": {"standard": "BT709", "transfer": "SDR"}}
    ])
}

#[test]
fn smooth_retime_exports_natively() {
    let route = call(request(
        false,
        json!([{"mediaId": "slow", "speed": 0.25, "smoothRetime": true}]),
        json!([{"id": "slow", "frameRate": {"num": 30, "den": 1}}]),
    ))
    .unwrap();
    assert!(route["compatibility"].is_null());
    assert_eq!(route["video"]["format"], 21);
}

#[test]
fn hdr_sources_tone_map_into_an_sdr_export_natively() {
    let route = call(request(
        false,
        json!([{"mediaId": "hlg"}, {"mediaId": "sdr"}]),
        hlg_and_sdr(),
    ))
    .unwrap();
    assert!(route["compatibility"].is_null());
    assert_eq!(route["video"]["transfer"], 3);
    assert_eq!(route["video"]["convertSdr"], false);
}

#[test]
fn a_main10_export_cannot_mix_hdr_and_sdr_sources() {
    let route = call(request(
        true,
        json!([{"mediaId": "hlg"}, {"mediaId": "sdr"}]),
        hlg_and_sdr(),
    ))
    .unwrap();
    assert!(route["video"].is_null());
    assert_eq!(route["unavailable"], true);
}

#[test]
fn a_main10_export_of_hdr_sources_keeps_their_transfer() {
    let route = call(request(true, json!([{"mediaId": "hlg"}]), hlg_and_sdr())).unwrap();
    assert_eq!(route["video"]["format"], 54);
    assert_eq!(route["video"]["transfer"], 7);
}
