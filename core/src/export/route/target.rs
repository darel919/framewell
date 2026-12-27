use super::Request;
use super::hold::RouteProblem;
use crate::export::content::Content;
use crate::export::delivery::DeliveryTarget;
use crate::model::{ColourIntent, ColourTransfer, SequenceColourPolicy};

pub(super) fn resolve_target(
    request: &Request,
    policy: &SequenceColourPolicy,
    content: &Content,
) -> Result<DeliveryTarget, RouteProblem> {
    let preset = &request.preset;
    if !policy.is_supported() {
        return Err(RouteProblem::UnsupportedColourPolicy);
    }
    if !preset.hdr {
        return DeliveryTarget::resolve(preset, ColourTransfer::Sdr)
            .map_err(|_| RouteProblem::DeliveryUnsupported);
    }
    let transfer = match policy.master() {
        Some(ColourIntent::Pq) => ColourTransfer::Pq,
        Some(ColourIntent::Hlg) => ColourTransfer::Hlg,
        Some(ColourIntent::Rec709) => return resolve_sdr_override(request),
        _ if policy.legacy => return match_source(request, content),
        _ => return Err(RouteProblem::UnresolvedHdrTarget),
    };
    DeliveryTarget::resolve(preset, transfer).map_err(|_| RouteProblem::DeliveryUnsupported)
}

fn resolve_sdr_override(request: &Request) -> Result<DeliveryTarget, RouteProblem> {
    let transfer = match request.hdr_override.as_deref() {
        Some("pq") => ColourTransfer::Pq,
        Some("hlg") => ColourTransfer::Hlg,
        _ => return Err(RouteProblem::SdrOverrideRequired),
    };
    DeliveryTarget::resolve_sdr_override(&request.preset, transfer)
        .map_err(|_| RouteProblem::DeliveryUnsupported)
}

fn match_source(request: &Request, content: &Content) -> Result<DeliveryTarget, RouteProblem> {
    if let Some(element) = &content.unknown_transfer_element {
        return Err(RouteProblem::UnknownSourceTransfer(element.clone()));
    }
    if let Some(element) = &content.mixed_element {
        return Err(RouteProblem::MixedSourceTransfers(element.clone()));
    }
    match content.video_transfer {
        Some(transfer @ (ColourTransfer::Pq | ColourTransfer::Hlg)) => {
            DeliveryTarget::resolve(&request.preset, transfer)
                .map_err(|_| RouteProblem::DeliveryUnsupported)
        }
        Some(ColourTransfer::Sdr) => resolve_sdr_override(request),
        _ => Err(RouteProblem::UnresolvedHdrTarget),
    }
}
