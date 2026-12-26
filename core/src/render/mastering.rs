use super::hdr_display::{SequenceMaster, has_hdr_contributor_within, sequence_master};
use super::output::active_sequence;
use crate::color::master::Master;
use crate::compositor::Domain;
use crate::model::{ColourTransfer, DEFAULT_GRAPHICS_WHITE_NITS, Project, Us};

pub(crate) const HDR_GRAPHICS_MAPPING_REVISION: u8 = 2;

pub(crate) fn managed(project: &Project) -> bool {
    active_sequence(project).is_ok_and(|sequence| !sequence.colour_policy.legacy)
}

pub(crate) fn custom_graphics_white(project: &Project) -> bool {
    active_sequence(project).is_ok_and(|sequence| {
        sequence.colour_policy.graphics_white_nits() != DEFAULT_GRAPHICS_WHITE_NITS
    })
}

pub(super) fn preview_domain(project: &Project, time: Us) -> Domain {
    if managed(project) {
        delivery_domain(project, time, ColourTransfer::Sdr)
    } else {
        Domain::Display
    }
}

pub(super) fn delivery_domain(project: &Project, time: Us, transfer: ColourTransfer) -> Domain {
    let master = match sequence_master(project) {
        SequenceMaster::Pq => Master::Pq,
        SequenceMaster::Hlg => Master::Hlg,
        SequenceMaster::Sdr | SequenceMaster::Unresolved => Master::Sdr,
    };
    let hdr_target = matches!(transfer, ColourTransfer::Pq | ColourTransfer::Hlg);
    let window = (time, time.saturating_add(1));
    if hdr_target || master.is_hdr() || has_hdr_contributor_within(project, Some(window)) {
        Domain::Mastered(master)
    } else {
        Domain::Display
    }
}
