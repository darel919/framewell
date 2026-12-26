use framewell_core::model::Project;
use framewell_core::render::hdr_display::{PreviewRange, preview_range};
use serde_json::json;

const SECOND: i64 = 1_000_000;

fn timeline(transfers: &[&str]) -> Project {
    let media: Vec<_> = transfers
        .iter()
        .enumerate()
        .map(|(index, transfer)| {
            json!({
                "id": format!("m{index}"), "uri": format!("m{index}.mp4"), "kind": "video",
                "width": 4, "height": 4,
                "colour": {"standard": "BT2020", "transfer": transfer},
            })
        })
        .collect();
    let tracks: Vec<_> = (0..transfers.len())
        .map(|index| {
            json!({"id": format!("v{index}"), "kind": "video", "clips": [{
                "id": format!("c{index}"), "mediaId": format!("m{index}"),
                "startUs": 0, "durationUs": SECOND, "sourceInUs": 0,
            }]})
        })
        .collect();
    serde_json::from_value(json!({
        "activeSequenceId": "seq",
        "media": media,
        "sequences": [{"id": "seq", "name": "Main", "width": 4, "height": 4, "tracks": tracks}],
    }))
    .expect("timeline fixture")
}

#[test]
fn only_a_uniform_hdr_timeline_keeps_the_hdr_window_and_mixed_or_software_is_tone_mapped() {
    assert_eq!(preview_range(&timeline(&["SDR"]), false), PreviewRange::Sdr);
    assert_eq!(
        preview_range(&timeline(&["HLG", "HLG"]), false),
        PreviewRange::Hdr
    );
    assert_eq!(
        preview_range(&timeline(&["HLG", "PQ"]), false),
        PreviewRange::ToneMappedMixed
    );
    assert_eq!(
        preview_range(&timeline(&["HLG", "SDR"]), false),
        PreviewRange::ToneMappedMixed
    );
    assert_eq!(
        preview_range(&timeline(&["HLG", "HLG"]), true),
        PreviewRange::ToneMappedSoftware
    );
}
