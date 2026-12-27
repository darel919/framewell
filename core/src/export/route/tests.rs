use super::problems::lut_checkpoint;
use super::{Request, SOFTWARE_HDR_DELIVERY, composing_renderer};
use crate::export::content::Content;
use crate::export::delivery::DeliveryTarget;
use crate::model::{Clip, ColourTransfer, Renderer};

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
