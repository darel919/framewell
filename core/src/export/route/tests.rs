use super::problems::lut_checkpoint;
use super::{Request, SOFTWARE_HDR_DELIVERY, composing_renderer};
use crate::export::content::Content;
use crate::export::delivery::DeliveryTarget;
use crate::model::{
    Clip, ColourTransfer, Media, MediaKind, Project, Renderer, StillEvidence, StillProfile,
};

#[test]
fn mixed_content_keeps_gpu_for_sdr_and_uses_software_for_main10() {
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
        ..Content::default()
    };
    let sdr = DeliveryTarget::resolve(&request.preset, ColourTransfer::Sdr).expect("SDR target");
    let pq = DeliveryTarget::resolve(&request.preset, ColourTransfer::Pq).expect("PQ target");
    assert_eq!(
        composing_renderer(Renderer::Vulkan, &mixed, &sdr),
        (Renderer::Vulkan, None)
    );
    assert_eq!(
        composing_renderer(Renderer::OpenGlEs, &mixed, &pq),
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
        composing_renderer(Renderer::OpenGlEs, &content, &target),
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
fn delivery_with_a_master_transform_uses_software_and_the_selected_encoder() {
    let request: Request = serde_json::from_value(serde_json::json!({
        "project": {
            "renderer": "software",
            "sequences": [{
                "id": "sequence-main",
                "colourPolicy": {"intent": "rec709"},
                "tracks": []
            }]
        },
        "software": true,
        "preset": {
            "id": "hdr",
            "videoMime": "video/hevc",
            "videoBitrate": 12000000,
            "frameRate": {"num": 30, "den": 1},
            "hdr": true,
            "shortEdge": 1080
        },
        "audioOnly": false,
        "hdrOverride": "pq",
        "encoders": [{"name": "main10", "formats": [54], "profiles": [2]}]
    }))
    .expect("request");

    let route = super::choose(request).expect("route decision");

    assert!(!route.unavailable, "{:?}", route.problem);
    assert_eq!(route.renderer, Renderer::Software);
    assert_eq!(
        route.video.as_ref().map(|video| video.renderer),
        Some(Renderer::Software)
    );
    assert!(
        route
            .target
            .is_some_and(|target| target.output_transform.is_some())
    );
    assert!(route.problem.is_none());
}

#[test]
fn an_sdr_target_with_a_hdr_master_transform_forces_software() {
    let preset: super::super::identity::Preset = serde_json::from_value(serde_json::json!({
        "id": "sdr",
        "videoMime": "video/hevc",
        "videoBitrate": 12000000,
        "frameRate": {"num": 30, "den": 1},
        "hdr": false,
        "shortEdge": 1080,
        "delivery": null
    }))
    .expect("SDR preset");
    let target =
        DeliveryTarget::resolve_master_override(&preset, ColourTransfer::Hlg, ColourTransfer::Sdr)
            .expect("cross-master SDR target");

    assert_eq!(
        composing_renderer(Renderer::OpenGlEs, &Content::default(), &target),
        (Renderer::Software, None)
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

fn hdr_target() -> DeliveryTarget {
    let preset: super::super::identity::Preset = serde_json::from_value(serde_json::json!({
        "id": "hdr",
        "videoMime": "video/hevc",
        "videoBitrate": 12000000,
        "frameRate": {"num": 30, "den": 1},
        "hdr": true,
        "shortEdge": 1080,
        "delivery": null
    }))
    .expect("HDR preset");
    DeliveryTarget::resolve(&preset, ColourTransfer::Pq).expect("HDR target")
}

fn content_still(evidence: Option<StillEvidence>) -> (Project, Clip) {
    let media = Media {
        id: "still-1".into(),
        uri: "content://photos/1".into(),
        kind: MediaKind::Image,
        still_evidence: evidence.map(Box::new),
        ..Media::default()
    };
    let project = Project {
        media: vec![media],
        ..Project::default()
    };
    let clip = Clip {
        id: "clip-1".into(),
        media_id: Some("still-1".into()),
        ..Clip::default()
    };
    (project, clip)
}

fn android_colour_request(accepted: bool) -> Request {
    let signal = serde_json::json!({
        "primaries": 9,
        "transfer": 16,
        "matrix": 9,
        "fullRange": false
    });
    let project = serde_json::json!({
        "renderer": "software",
        "activeSequenceId": "main",
        "media": [{
            "id": "source",
            "uri": "content://video/1",
            "kind": "video",
            "durationUs": 1000000,
            "videoTracks": [{"index": 0, "mime": "video/hevc", "width": 1, "height": 1}],
            "selectedVideoTrackIndex": 0,
            "colourEvidence": {"androidFormat": {"signal": signal}},
            "acceptedInput": accepted.then_some(serde_json::json!({"signal": signal}))
        }],
        "sequences": [{
            "id": "main",
            "width": 1,
            "height": 1,
            "colourPolicy": {"intent": "pq"},
            "tracks": [{"id": "video", "kind": "video", "clips": [
                {"id": "clip", "mediaId": "source", "durationUs": 1000000}
            ]}]
        }]
    });
    serde_json::from_value(serde_json::json!({
        "project": project,
        "software": true,
        "preset": {
            "id": "hdr",
            "videoMime": "video/hevc",
            "videoBitrate": 12000000,
            "frameRate": {"num": 30, "den": 1},
            "hdr": true,
            "shortEdge": 1080,
            "delivery": null
        },
        "audioOnly": false,
        "encoders": [{"name": "main10", "formats": [54], "profiles": [2]}]
    }))
    .expect("Android evidence export request")
}

#[test]
fn hdr_export_holds_uninspected_content_stills() {
    let target = hdr_target();
    let (project, clip) = content_still(None);

    let uninspected_problem = super::problems::still_problem(&project, &[&clip], &target);
    assert!(matches!(
        uninspected_problem,
        Some(super::RouteProblem::StillHdrLimitation(_))
    ));
}

#[test]
fn hdr_export_keeps_inspected_content_photos_eligible() {
    let target = hdr_target();
    let (project, clip) = content_still(Some(StillEvidence {
        profile: StillProfile::DisplayP3,
        ..StillEvidence::default()
    }));

    assert_eq!(
        super::problems::still_problem(&project, &[&clip], &target),
        None
    );
}

#[test]
fn android_only_colour_evidence_holds_export_until_assumption_is_accepted() {
    let held = super::route(android_colour_request(false)).expect("unresolved route");
    assert!(held.unavailable);
    assert_eq!(held.problem_code, Some("sourceInterpretationUnresolved"));
    assert!(held.video.is_none());

    let accepted = super::route(android_colour_request(true)).expect("accepted route");
    assert!(!accepted.unavailable);
    assert_eq!(accepted.renderer, Renderer::Software);
    assert_eq!(
        accepted.video.as_ref().map(|video| video.renderer),
        Some(Renderer::Software)
    );
    assert_eq!(
        accepted.compatibility,
        Some(super::SOFTWARE_INPUT_INTERPRETATION)
    );
}
