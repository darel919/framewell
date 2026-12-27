use super::Issue;
use crate::export::bitstream::Signal;
use crate::export::colour::{FieldValue, Source};
use crate::export::delivery::DeliveryTarget;
use crate::export::identity::Preset;
use crate::export::mp4::SampleDescription;
use crate::export::range::ExportRange;
use crate::export::signal::colour_issue;
use crate::model::ColourTransfer;

#[test]
fn pq_target_observed_as_hlg_holds_with_field_expected_observed_source_and_route() {
    let preset: Preset = serde_json::from_value(serde_json::json!({
        "id": "hdr-pq",
        "videoMime": "video/hevc",
        "videoBitrate": 12_000_000,
        "frameRate": {"num": 30, "den": 1},
        "hdr": true,
        "shortEdge": 1080
    }))
    .expect("HDR preset");
    let target = DeliveryTarget::resolve(&preset, ColourTransfer::Pq).expect("PQ target");
    let track = SampleDescription {
        mime: "video/hevc".to_owned(),
        container_colour: vec![Signal {
            primaries: Some(9),
            transfer: Some(18),
            matrix: Some(9),
            full_range: Some(false),
        }],
        icc: false,
        headers: Vec::new(),
        hdr_metadata: false,
        display_rotation: Some(0),
        content_light: None,
    };
    let finding = colour_issue(&target, &track, None).expect("transfer mismatch");
    let range = ExportRange {
        start_us: 0,
        end_us: 2_000_000,
    };
    let hold = Issue::Delivery { finding }.hold(Some(range), Some("vulkan"));

    assert_eq!(hold.field, "transfer");
    assert_eq!(hold.expected, FieldValue::Code("pq"));
    assert_eq!(hold.observed, FieldValue::Code("hlg"));
    assert_eq!(hold.source, Source::Container);
    assert_eq!(hold.range, Some(range));
    assert_eq!(hold.route.as_deref(), Some("vulkan"));
    let wire = serde_json::to_value(&hold).expect("hold serializes for the UI");
    assert_eq!(
        wire["expected"],
        serde_json::json!({ "kind": "code", "value": "pq" })
    );
    assert_eq!(
        wire["observed"],
        serde_json::json!({ "kind": "code", "value": "hlg" })
    );
}
