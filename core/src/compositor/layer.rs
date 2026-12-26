use super::frame::Frame;
use super::transition::ActiveTransition;
use crate::color::master::{Contributor, DIFFUSE_WHITE_NITS, Master, SDR_WHITE_NITS};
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
    pub(crate) fn graphics_white_scale(self, contributor: Contributor) -> f64 {
        let sdr = matches!(
            contributor,
            Contributor::Sdr | Contributor::Srgb | Contributor::DisplayP3
        );
        match self.domain {
            Domain::Mastered(master) if master.is_hdr() && sdr => {
                f64::from(self.graphics_white_nits) / DIFFUSE_WHITE_NITS
            }
            _ => 1.0,
        }
    }

    pub(crate) fn look_white_nits(self, contributor: Contributor) -> f64 {
        match self.domain {
            Domain::Mastered(master) if master.is_hdr() => {
                self.graphics_white_scale(contributor) * DIFFUSE_WHITE_NITS
            }
            _ => SDR_WHITE_NITS,
        }
    }
}
