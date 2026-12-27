use super::{Request, SOFTWARE_HDR_DELIVERY, composing_renderer};
use crate::export::content::Content;
use crate::export::delivery::DeliveryTarget;
use crate::model::{ColourTransfer, Renderer};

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
