use super::problems::lut_checkpoint;
use super::target::resolve_target;
use super::{Request, RouteProblem, SOFTWARE_HDR_DELIVERY, composing_renderer};
use crate::export::content::Content;
use crate::export::delivery::DeliveryTarget;
use crate::model::{Clip, ColourTransfer, Renderer, SequenceColourPolicy};

#[test]
fn managed_mixed_content_keeps_gpu_for_sdr_and_uses_software_for_main10() {
    let request: Request = serde_json::from_value(serde_json::json!({
        "project": {},
        "software": false,
        "preset": {
            "id": "mixed", "videoMime": "video/hevc", "videoBitrate": 12_000_000,
            "frameRate": {"num": 30, "den": 1}, "hdr": false, "shortEdge": 1080
        },
        "audioOnly": false,
        "encoders": []
    }))
    .expect("route request");
    let mixed = Content {
        mixed_transfers: true,
        ..Content::default()
    };
    let sdr = DeliveryTarget::resolve(&request.preset, ColourTransfer::Sdr).expect("SDR target");
    let pq = DeliveryTarget::resolve(&request.preset, ColourTransfer::Pq).expect("PQ target");
    assert_eq!(
        composing_renderer(Renderer::Vulkan, &request, &mixed, &sdr, true),
        (Renderer::Vulkan, None)
    );
    assert_eq!(
        composing_renderer(Renderer::OpenGlEs, &request, &mixed, &pq, true),
        (Renderer::Software, Some(SOFTWARE_HDR_DELIVERY))
    );
}

#[test]
fn saved_input_interpretations_select_software_before_media3() {
    let request: Request = serde_json::from_value(serde_json::json!({
        "project": {},
        "software": false,
        "preset": {
            "id": "sdr", "videoMime": "video/avc", "videoBitrate": 12000000,
            "frameRate": {"num": 30, "den": 1}, "hdr": false, "shortEdge": 1080
        },
        "audioOnly": false,
        "encoders": []
    }))
    .expect("route request");
    let content = Content {
        native_interpretation: true,
        ..Content::default()
    };
    let target = DeliveryTarget::resolve(&request.preset, ColourTransfer::Sdr).expect("SDR target");
    assert_eq!(
        composing_renderer(Renderer::OpenGlEs, &request, &content, &target, true),
        (
            Renderer::Software,
            Some(super::SOFTWARE_INPUT_INTERPRETATION)
        )
    );
}

#[test]
fn held_dissolve_frames_select_software_and_version_the_route_checkpoint() {
    let request: Request = serde_json::from_value(serde_json::json!({
        "project": {
            "activeSequenceId": "main", "renderer": "openGlEs",
            "media": [
                {"id": "out", "uri": "out.mp4", "kind": "video", "durationUs": 2000000,
                 "videoTracks": [{"index": 0, "mime": "video/avc", "width": 1280, "height": 720}], "selectedVideoTrackIndex": 0,
                 "colourEvidence": {"codec": [{"signal": {"primaries": 1, "transfer": 1, "matrix": 1, "fullRange": false}}]}},
                {"id": "in", "uri": "in.mp4", "kind": "video", "durationUs": 10000000,
                 "videoTracks": [{"index": 0, "mime": "video/avc", "width": 1280, "height": 720}], "selectedVideoTrackIndex": 0,
                 "colourEvidence": {"codec": [{"signal": {"primaries": 1, "transfer": 1, "matrix": 1, "fullRange": false}}]}}
            ],
            "sequences": [{
                "id": "main", "width": 1280, "height": 720, "fpsNum": 30, "fpsDen": 1,
                "colourPolicy": {"intent": "rec709"},
                "tracks": [{"id": "v", "kind": "video", "clips": [
                    {"id": "out", "mediaId": "out", "durationUs": 2000000},
                    {"id": "in", "mediaId": "in", "startUs": 2000000, "durationUs": 2000000,
                     "transitionIn": {"kind": "crossDissolve", "durationUs": 500000}}
                ]}]
            }]
        },
        "software": false,
        "preset": {
            "id": "sdr", "videoMime": "video/avc", "videoBitrate": 12000000,
            "frameRate": {"num": 30, "den": 1}, "hdr": false, "shortEdge": 720
        },
        "audioOnly": false,
        "encoders": [{"name": "sdr-encoder", "formats": [21, 2130708361], "profiles": [8]}]
    }))
    .expect("held dissolve route request");
    let route = super::choose(request).expect("route decision");
    assert!(!route.unavailable, "{:?}", route.problem);
    assert_eq!(route.renderer, Renderer::Software);
    assert_eq!(
        route.video.as_ref().map(|video| video.renderer),
        Some(Renderer::Software)
    );
    assert_eq!(route.compatibility, Some(super::SOFTWARE_HELD_FRAMES));
    assert!(
        route
            .checkpoint
            .contains("|native-software-v2:interpretation=false:track=false:held=true")
    );
}

#[test]
fn a_lut_rewritten_in_place_changes_the_resume_checkpoint() {
    let path = std::env::temp_dir().join(format!("framewell-route-{}.cube", std::process::id()));
    let clip = Clip {
        lut_path: Some(path.to_string_lossy().into_owned()),
        ..Clip::default()
    };
    std::fs::write(&path, "first").expect("LUT file");
    let before = lut_checkpoint(&[&clip]).expect("first digest");
    std::fs::write(&path, "second").expect("LUT file");
    let after = lut_checkpoint(&[&clip]).expect("second digest");
    std::fs::remove_file(&path).expect("remove LUT file");
    assert_ne!(before, after);
    assert_eq!(lut_checkpoint(&[&Clip::default()]), Ok(None));
}

#[test]
fn sdr_to_hdr_resume_checkpoint_versions_the_graphics_mapping() {
    let request: Request = serde_json::from_value(serde_json::json!({
        "project": {"renderer": "software", "sequences": [{"id": "sequence-main", "colourPolicy": {"intent": "rec709"}, "tracks": []}]},
        "software": true,
        "preset": {"id": "hdr", "videoMime": "video/hevc", "videoBitrate": 12000000,
            "frameRate": {"num": 30, "den": 1}, "hdr": true, "shortEdge": 1080},
        "audioOnly": false, "hdrOverride": "hlg", "encoders": []
    })).expect("request");
    let route = super::choose(request).expect("route");
    let revision = crate::render::mastering::HDR_GRAPHICS_MAPPING_REVISION;
    assert!(
        route
            .checkpoint
            .contains(&format!("|hdr-graphics-v{revision}:203"))
    );
}

#[test]
fn render_checkpoint_versions_compositing_before_native_or_media3_selection() {
    for software in [true, false] {
        let request: Request = serde_json::from_value(serde_json::json!({
            "project": {"renderer": "openGlEs", "sequences": [{"id": "sequence-main", "colourPolicy": {"intent": "rec709"}, "tracks": []}]},
            "software": software,
            "preset": {"id": "sdr", "videoMime": "video/avc", "videoBitrate": 12000000,
                "frameRate": {"num": 30, "den": 1}, "hdr": false, "shortEdge": 1080},
            "audioOnly": false, "encoders": []
        })).expect("request");
        let route = super::choose(request).expect("route");
        assert!(route.checkpoint.contains("|composite-v2"));
    }
}

#[test]
fn mixed_legacy_sources_hold_on_the_first_element_that_disagrees() {
    let request: Request = serde_json::from_value(serde_json::json!({
        "project": {},
        "software": false,
        "preset": {
            "id": "hdr", "videoMime": "video/hevc", "videoBitrate": 12000000,
            "frameRate": {"num": 30, "den": 1}, "hdr": true, "shortEdge": 1080
        },
        "audioOnly": false,
        "encoders": []
    }))
    .expect("route request");
    let content = Content {
        mixed_transfers: true,
        mixed_element: Some("Interview B".into()),
        ..Content::default()
    };
    let policy = SequenceColourPolicy {
        legacy: true,
        ..SequenceColourPolicy::default()
    };
    assert!(matches!(
        resolve_target(&request, &policy, &content),
        Err(RouteProblem::MixedSourceTransfers(element)) if element == "Interview B"
    ));
}
