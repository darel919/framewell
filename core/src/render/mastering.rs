use super::hdr_display::{SequenceMaster, sequence_master};
use super::output::active_sequence;
use crate::color::master::Master;
use crate::compositor::Domain;
use crate::model::Project;

pub(crate) const HDR_GRAPHICS_MAPPING_REVISION: u8 = 2;
pub(crate) const LINEAR_COMPOSITION_REVISION: u8 = 1;

pub(super) fn preview_domain(project: &Project) -> Domain {
    delivery_domain(project)
}

pub(super) fn delivery_domain(project: &Project) -> Domain {
    let master = match sequence_master(project) {
        SequenceMaster::Pq => Master::Pq,
        SequenceMaster::Hlg => Master::Hlg,
        SequenceMaster::Sdr | SequenceMaster::Unresolved => Master::Sdr,
    };
    Domain::Mastered(master)
}
