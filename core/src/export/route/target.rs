use super::Request;
use crate::export::content::Content;
use crate::export::delivery::DeliveryTarget;
use crate::model::{ColourIntent, ColourTransfer, SequenceColourPolicy};

pub(super) const UNRESOLVED_TARGET: &str =
    "Choose a sequence colour target before exporting this sequence.";
const SDR_SEQUENCE_OVERRIDE: &str =
    "This HDR delivery on an SDR sequence needs an explicit PQ or HLG output transform.";

pub(super) fn resolve_target(
    request: &Request,
    policy: &SequenceColourPolicy,
    content: &Content,
) -> Result<DeliveryTarget, String> {
    let preset = &request.preset;
    if !policy.is_supported() {
        return Err("The sequence uses an unsupported colour policy.".to_owned());
    }
    if !preset.hdr {
        return DeliveryTarget::resolve(preset, ColourTransfer::Sdr).map_err(str::to_owned);
    }
    let transfer = match policy.master() {
        Some(ColourIntent::Pq) => ColourTransfer::Pq,
        Some(ColourIntent::Hlg) => ColourTransfer::Hlg,
        Some(ColourIntent::Rec709) => return resolve_sdr_override(request),
        _ if policy.legacy => return match_source(request, content),
        _ => {
            return Err(
                "The HDR target is unresolved. Choose an explicit sequence target.".to_owned(),
            );
        }
    };
    DeliveryTarget::resolve(preset, transfer).map_err(str::to_owned)
}

fn resolve_sdr_override(request: &Request) -> Result<DeliveryTarget, String> {
    let transfer = match request.hdr_override.as_deref() {
        Some("pq") => ColourTransfer::Pq,
        Some("hlg") => ColourTransfer::Hlg,
        _ => return Err(SDR_SEQUENCE_OVERRIDE.to_owned()),
    };
    DeliveryTarget::resolve_sdr_override(&request.preset, transfer).map_err(str::to_owned)
}

fn match_source(request: &Request, content: &Content) -> Result<DeliveryTarget, String> {
    if let Some(element) = &content.unknown_transfer_element {
        return Err(format!(
            "HDR target is unresolved because {element} has no supported source transfer. Choose an explicit sequence target."
        ));
    }
    if content.mixed_transfers {
        let first = content
            .first_video_element
            .as_deref()
            .unwrap_or("the first video element");
        let mixed = content
            .mixed_element
            .as_deref()
            .unwrap_or("another video element");
        return Err(format!(
            "HDR target is unresolved because source transfers disagree between {first} and {mixed}. Choose an explicit sequence target."
        ));
    }
    match content.video_transfer {
        Some(transfer @ (ColourTransfer::Pq | ColourTransfer::Hlg)) => {
            DeliveryTarget::resolve(&request.preset, transfer).map_err(str::to_owned)
        }
        Some(ColourTransfer::Sdr) => resolve_sdr_override(request),
        _ => Err("The HDR target is unresolved. Choose an explicit sequence target.".to_owned()),
    }
}
