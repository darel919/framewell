use super::space::{DIFFUSE_WHITE_NITS, Master, SDR_WHITE_NITS};
use crate::color::gamut::{Rgb, apply, rec709_to_rec2020, rec2020_to_rec709};
use crate::color::hdr::{hlg_display_nits_to_signal, hlg_signal_to_display_nits, pq_eotf, pq_oetf};
use crate::color::rec709::{eotf, oetf};
use crate::model::LutColourSpace;
use crate::render::Lut3d;

pub fn look_in_space(
    code: [f32; 3],
    lut: &Lut3d,
    space: LutColourSpace,
    master: Master,
) -> [f32; 3] {
    if space == LutColourSpace::Rec709 {
        return lut.apply(code);
    }
    let white = white_nits(master);
    let linear_2020_nits = apply(
        rec709_to_rec2020(),
        code.map(|value| eotf(f64::from(value)) * white),
    );
    let signal = to_space(linear_2020_nits, space).map(|value| value as f32);
    let output_2020_nits = from_space(lut.apply(signal).map(f64::from), space);
    apply(rec2020_to_rec709(), output_2020_nits)
        .map(|nit| oetf((nit / white).clamp(0.0, 1.0)) as f32)
}

fn white_nits(master: Master) -> f64 {
    if master.is_hdr() {
        DIFFUSE_WHITE_NITS
    } else {
        SDR_WHITE_NITS
    }
}

fn to_space(nits: Rgb, space: LutColourSpace) -> Rgb {
    match space {
        LutColourSpace::Rec709 => nits,
        LutColourSpace::Pq => nits.map(pq_oetf),
        LutColourSpace::Hlg => hlg_display_nits_to_signal(nits),
    }
}

fn from_space(signal: Rgb, space: LutColourSpace) -> Rgb {
    match space {
        LutColourSpace::Rec709 => signal,
        LutColourSpace::Pq => signal.map(pq_eotf),
        LutColourSpace::Hlg => hlg_signal_to_display_nits(signal),
    }
}
