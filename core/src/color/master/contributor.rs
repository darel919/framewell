use super::space::Master;
use super::tone::{finite_nonnegative, hdr_to_sdr_v2, highlight_knee};
use crate::color::gamut::{Rgb, apply, display_p3_to_rec2020, rec709_to_rec2020};
use crate::color::hdr::{hlg_signal_to_display_nits, pq_eotf};
use crate::color::rec709::{eotf, srgb_eotf};
use crate::color::transfer_constants::WORKING_WHITE_NITS;
use crate::model::{ColourTransfer, LutColourSpace, PreMapping};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Contributor {
    Sdr,
    Srgb,
    DisplayP3,
    Composite,
    Pq,
    Hlg,
}

impl Contributor {
    pub fn is_encoded(self) -> bool {
        matches!(self, Self::Sdr | Self::Pq | Self::Hlg)
    }

    pub fn of_transfer(transfer: Option<ColourTransfer>) -> Self {
        match transfer {
            Some(ColourTransfer::Pq) => Self::Pq,
            Some(ColourTransfer::Hlg) => Self::Hlg,
            _ => Self::Sdr,
        }
    }

    pub fn of_lut_space(space: LutColourSpace) -> Self {
        match space {
            LutColourSpace::Rec709 => Self::Sdr,
            LutColourSpace::Pq => Self::Pq,
            LutColourSpace::Hlg => Self::Hlg,
        }
    }

    pub fn is_hdr(self) -> bool {
        matches!(self, Self::Pq | Self::Hlg)
    }
}

pub fn to_composite(
    contributor: Contributor,
    master: Master,
    code: [f32; 3],
    pre: PreMapping,
) -> Rgb {
    let diffuse_white = master.diffuse_white_composite();
    match contributor {
        Contributor::Sdr => sdr_composite(code).map(|value| value * diffuse_white),
        Contributor::Srgb => apply(rec709_to_rec2020(), code.map(|v| srgb_eotf(f64::from(v))))
            .map(|value| value * diffuse_white),
        Contributor::DisplayP3 => display_p3_composite(code).map(|value| value * diffuse_white),
        Contributor::Composite => code.map(f64::from),
        Contributor::Pq | Contributor::Hlg => {
            hdr_composite(exposed_hdr_nits(contributor, code, pre), master, pre)
        }
    }
}

pub fn sdr_composite(code: [f32; 3]) -> Rgb {
    apply(
        rec709_to_rec2020(),
        code.map(|value| eotf(f64::from(value))),
    )
}

pub fn display_p3_composite(code: [f32; 3]) -> Rgb {
    apply(
        display_p3_to_rec2020(),
        code.map(|value| srgb_eotf(f64::from(value))),
    )
}

fn hlg_nits(code: [f32; 3]) -> Rgb {
    hlg_signal_to_display_nits(code.map(|value| f64::from(value).clamp(0.0, 1.0)))
}

pub(crate) fn exposed_hdr_nits(contributor: Contributor, code: [f32; 3], pre: PreMapping) -> Rgb {
    let nits = if contributor == Contributor::Pq {
        code.map(|value| pq_eotf(f64::from(value)))
    } else {
        hlg_nits(code)
    };
    let gain = exposure_gain(pre.exposure_stops);
    nits.map(|nit| finite_nonnegative(nit) * gain)
}

fn hdr_composite(exposed: Rgb, master: Master, pre: PreMapping) -> Rgb {
    match master {
        Master::Sdr => {
            let knee = highlight_knee(pre.highlight_recovery);
            hdr_to_sdr_v2(exposed, knee).map(|nit| nit / WORKING_WHITE_NITS)
        }
        Master::Pq | Master::Hlg => exposed.map(|nit| nit / WORKING_WHITE_NITS),
    }
}

pub(super) fn exposure_gain(stops: f32) -> f64 {
    let stops = if stops.is_finite() {
        f64::from(stops.clamp(-8.0, 8.0))
    } else {
        0.0
    };
    stops.exp2()
}
