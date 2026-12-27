use super::frame::Frame;
use super::transition::ActiveTransition;
use crate::color::master::{Contributor, DIFFUSE_WHITE_NITS, Master, SDR_WHITE_NITS};
use crate::color::transfer_constants::WORKING_WHITE_NITS;
use crate::model::{Clip, Us};
use crate::render::Lut3d;

#[derive(Debug, Clone, Copy)]
pub struct Layer<'a> {
    pub source: &'a Frame,
    pub clip: &'a Clip,
    pub lut: Option<&'a Lut3d>,
    pub transition: Option<ActiveTransition>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Domain {
    Display,
    Mastered(Master),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Output {
    pub width: usize,
    pub height: usize,
    pub time_us: Us,
    pub domain: Domain,
    pub graphics_white_nits: u32,
}

impl Output {
    pub(crate) fn look_white_nits(self, contributor: Contributor) -> f64 {
        match self.domain {
            Domain::Mastered(master) if master.is_hdr() && is_sdr_graphics(contributor) => {
                f64::from(self.graphics_white_nits)
            }
            Domain::Mastered(master) if master.is_hdr() => DIFFUSE_WHITE_NITS,
            _ => SDR_WHITE_NITS,
        }
    }

    pub(crate) fn graphics_white_scale(self, contributor: Contributor) -> f64 {
        match self.domain {
            Domain::Display => 1.0,
            Domain::Mastered(_) => self.look_white_nits(contributor) / WORKING_WHITE_NITS,
        }
    }

    pub(crate) fn blend_white(self) -> f64 {
        match self.domain {
            Domain::Display => 1.0,
            Domain::Mastered(master) => master.diffuse_white_composite(),
        }
    }
}

fn is_sdr_graphics(contributor: Contributor) -> bool {
    matches!(
        contributor,
        Contributor::Sdr | Contributor::Srgb | Contributor::DisplayP3
    )
}
