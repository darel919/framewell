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
        if let Some(master) = hdr_transfer(policy.master()) {
            return DeliveryTarget::resolve_master_override(preset, master, ColourTransfer::Sdr)
                .map_err(|_| RouteProblem::DeliveryUnsupported);
        }
        return DeliveryTarget::resolve(preset, ColourTransfer::Sdr)
            .map_err(|_| RouteProblem::DeliveryUnsupported);
    }
    let master = match policy.master() {
        Some(ColourIntent::Pq) => ColourTransfer::Pq,
        Some(ColourIntent::Hlg) => ColourTransfer::Hlg,
        Some(ColourIntent::Rec709) => return resolve_sdr_override(request),
        _ if policy.legacy => return match_source(request, content),
        _ => return Err(RouteProblem::UnresolvedHdrTarget),
    };
    let transfer = request
        .hdr_override
        .as_deref()
        .map(override_transfer)
        .transpose()?
        .unwrap_or(master);
    DeliveryTarget::resolve_master_override(preset, master, transfer)
        .map_err(|_| RouteProblem::DeliveryUnsupported)
}

fn resolve_sdr_override(request: &Request) -> Result<DeliveryTarget, RouteProblem> {
    let transfer = request
        .hdr_override
        .as_deref()
        .map(override_transfer)
        .transpose()?
        .ok_or(RouteProblem::SdrOverrideRequired)?;
    DeliveryTarget::resolve_sdr_override(&request.preset, transfer)
        .map_err(|_| RouteProblem::DeliveryUnsupported)
}

fn override_transfer(transfer: &str) -> Result<ColourTransfer, RouteProblem> {
    match transfer {
        "pq" => Ok(ColourTransfer::Pq),
        "hlg" => Ok(ColourTransfer::Hlg),
        _ => Err(RouteProblem::DeliveryUnsupported),
    }
}

fn hdr_transfer(master: Option<ColourIntent>) -> Option<ColourTransfer> {
    match master {
        Some(ColourIntent::Pq) => Some(ColourTransfer::Pq),
        Some(ColourIntent::Hlg) => Some(ColourTransfer::Hlg),
        _ => None,
    }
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
