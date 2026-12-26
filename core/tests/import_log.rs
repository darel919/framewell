use framewell_core::media::call;
use serde_json::{Value, json};

fn describe(request: Value) -> String {
    call(request)
        .expect("media request succeeds")
        .as_str()
        .expect("description is a string")
        .to_owned()
}

#[test]
fn logs_codec_bit_depth_chroma_and_colour_tags_of_a_10_bit_hevc_track() {
    let line = describe(json!({
        "op": "describeVideoTrack",
        "mime": "video/hevc",
        "profile": 2,
        "colourStandard": 6,
        "colourTransfer": 18,
        "colourRange": 2,
    }));
    assert_eq!(
        line,
        "codec=HEVC profile=2 bitDepth=10 chroma=4:2:0 colourStandard=BT2020(6) \
         colourTransfer=OTHER(18) colourRange=LIMITED(2)"
    );
}

#[test]
fn logs_unknown_and_untagged_fields_when_the_track_gives_none() {
    let line = describe(json!({
        "op": "describeVideoTrack",
        "mime": "video/x-unknown",
        "profile": null,
        "colourStandard": null,
        "colourTransfer": null,
        "colourRange": null,
    }));
    assert_eq!(
        line,
        "codec=video/x-unknown profile=unknown bitDepth=unknown chroma=unknown \
         colourStandard=untagged colourTransfer=untagged colourRange=untagged"
    );
}

#[test]
fn colour_tags_are_stored_only_when_the_track_carries_them() {
    let tags = |standard: Option<i32>, transfer: Option<i32>| {
        call(json!({
            "op": "videoTrackColour",
            "mime": "video/hevc",
            "profile": 2,
            "colourStandard": standard,
            "colourTransfer": transfer,
            "colourRange": null,
        }))
        .expect("media request succeeds")
    };
    assert_eq!(
        tags(Some(6), Some(7)),
        json!({ "standard": "BT2020", "transfer": "HLG" })
    );
    assert_eq!(tags(None, None), Value::Null);
}
