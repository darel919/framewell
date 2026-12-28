use framewell_core::export::call;
use serde_json::{Value, json};

fn request(intent: &str, preset_hdr: bool, range: (i64, i64)) -> Value {
    json!({
        "op": "renderRoute",
        "project": {
            "renderer": "software",
            "activeSequenceId": "main",
            "sequences": [{
                "id": "main",
                "colourPolicy": {"intent": intent},
                "tracks": [{"clips": [
                    {"mediaId": "sdr", "startUs": 0, "durationUs": 1000000},
                    {"mediaId": "pq", "startUs": 1000000, "durationUs": 1000000}
                ]}]
            }],
            "media": [
                {"id": "sdr", "kind": "video", "uri": "sdr.mp4",
                    "videoTracks": [{"index": 0, "mime": "video/avc", "width": 64, "height": 64}],
                    "selectedVideoTrackIndex": 0,
                    "colour": {"standard": "BT709", "transfer": "SDR"},
                    "colourEvidence": {"codec": [{"signal": {
                        "primaries": 1, "transfer": 1, "matrix": 1, "fullRange": false
                    }}]}},
                {"id": "pq", "kind": "video", "uri": "pq.mp4",
                    "videoTracks": [{"index": 0, "mime": "video/avc", "width": 64, "height": 64}],
                    "selectedVideoTrackIndex": 0,
                    "colour": {"standard": "BT2020", "transfer": "PQ"},
                    "colourEvidence": {"codec": [{"signal": {
                        "primaries": 9, "transfer": 16, "matrix": 9, "fullRange": false
                    }}]}}
            ]
        },
        "preset": {
            "id": "generic",
            "videoMime": "video/hevc",
            "videoBitrate": 12000000,
            "frameRate": {"num": 30, "den": 1},
            "hdr": preset_hdr,
            "shortEdge": 1080
        },
        "audioOnly": false,
        "software": false,
        "encoders": [{"name": "hardware", "formats": [19, 21, 54], "profiles": [1, 2]}],
        "range": {"startUs": range.0, "endUs": range.1}
    })
}

#[test]
fn m08_sdr_only_range_of_pq_master_keeps_the_sequence_target() {
    let route = call(request("pq", true, (0, 1_000_000))).expect("range routes");
    assert_eq!(route["unavailable"], false);
    assert_eq!(route["target"]["transfer"], 16);
}

#[test]
fn m08_hdr_only_range_of_sdr_master_keeps_the_sequence_target() {
    let route = call(request("rec709", false, (1_000_000, 2_000_000))).expect("range routes");
    assert_eq!(route["unavailable"], false);
    assert_eq!(route["target"]["transfer"], 1);
    assert_eq!(route["video"]["transfer"], 3);
}
