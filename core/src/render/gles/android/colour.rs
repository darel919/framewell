use super::uniforms::Uniforms;
use crate::color::master::{Contributor, Master, gpu_exposure, highlight_knee};
use crate::compositor::Domain;
use crate::model::{LutColourSpace, PreMapping};
use crate::render::fault::Intent;

pub(super) fn contributor_index(contributor: Contributor) -> i32 {
    match contributor {
        Contributor::Sdr => 0,
        Contributor::Pq => 1,
        Contributor::Hlg => 2,
        Contributor::Composite => 3,
        Contributor::DisplayP3 => 4,
        Contributor::Srgb => 5,
    }
}

pub(super) fn input(
    program: &impl Uniforms,
    mastered_hdr: bool,
    source: Contributor,
    pre: PreMapping,
) {
    program.integer(c"contributor", contributor_index(source));
    program.integer(c"hdrMaster", mastered_hdr.into());
    program.pair(
        c"preMapping",
        [
            gpu_exposure(pre.exposure_stops),
            highlight_knee(pre.highlight_recovery) as f32,
        ],
    );
}

pub(super) fn look(program: &impl Uniforms, space: LutColourSpace, white_nits: f64) {
    program.integer(
        c"lutSpace",
        contributor_index(Contributor::of_lut_space(space)),
    );
    program.scalar(c"lookWhite", white_nits as f32);
}

pub(super) fn conversion(
    program: &impl Uniforms,
    space: LutColourSpace,
    source: Contributor,
    white_nits: f64,
) {
    program.integer(c"contributor", contributor_index(source));
    look(program, space, white_nits);
}

pub(crate) fn present(program: &impl Uniforms, domain: Domain, intent: Intent) {
    let mode = match domain {
        Domain::Display => 0,
        Domain::Mastered(Master::Sdr) => 1,
        Domain::Mastered(_) if intent == Intent::Export => 4,
        Domain::Mastered(Master::Pq) => 2,
        Domain::Mastered(Master::Hlg) => 3,
    };
    program.integer(c"masterDomain", mode);
}

pub(super) fn hdr_master(domain: Domain) -> bool {
    matches!(domain, Domain::Mastered(master) if master.is_hdr())
}
