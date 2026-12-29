use crate::model::ColourIntent;

use crate::color::transfer_constants::WORKING_WHITE_NITS;
pub use crate::color::transfer_constants::{DIFFUSE_WHITE_NITS, PEAK_NITS, SDR_WHITE_NITS};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Master {
    Sdr,
    Pq,
    Hlg,
}

impl Master {
    pub fn of(intent: ColourIntent) -> Option<Self> {
        match intent {
            ColourIntent::Rec709 => Some(Self::Sdr),
            ColourIntent::Pq => Some(Self::Pq),
            ColourIntent::Hlg => Some(Self::Hlg),
            ColourIntent::Automatic => None,
        }
    }

    pub fn is_hdr(self) -> bool {
        !matches!(self, Self::Sdr)
    }

    pub fn diffuse_white_nits(self) -> f64 {
        if self.is_hdr() {
            DIFFUSE_WHITE_NITS
        } else {
            SDR_WHITE_NITS
        }
    }

    pub fn diffuse_white_composite(self) -> f64 {
        self.diffuse_white_nits() / WORKING_WHITE_NITS
    }
}
