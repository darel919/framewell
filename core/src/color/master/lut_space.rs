use super::contributor::Contributor;
use crate::color::gamut::{
    Rgb, apply, display_p3_to_rec2020, rec709_to_rec2020, rec2020_to_rec709,
};
use crate::color::headroom::{
    hlg_to_nits as hlg_signal_to_display_nits, nits_to_hlg as hlg_display_nits_to_signal,
    pq_decode as pq_eotf, pq_encode as pq_oetf,
};
use crate::color::rec709::{eotf, oetf, srgb_eotf};
use crate::color::transfer_constants::WORKING_WHITE_NITS;
use crate::model::LutColourSpace;
use crate::render::Lut3d;

pub fn look_in_space(code: [f32; 3], lut: &Lut3d, space: LutColourSpace, white: f64) -> [f32; 3] {
    if space == LutColourSpace::Rec709 {
        return lut.apply_look(code);
    }
    let nits = source_nits(code, Contributor::Sdr, white);
    let signal = to_space(nits, space, white).map(|value| value as f32);
    let bounded = lut.domain.bounded(signal);
    let input = from_space(bounded.map(f64::from), space, white);
    let output = from_space(lut.apply(signal).map(f64::from), space, white);
    let adjusted = std::array::from_fn(|axis| nits[axis] + (output[axis] - input[axis]));
    apply(rec2020_to_rec709(), adjusted).map(|nit| oetf(nit / white) as f32)
}

pub fn convert_in_space(
    code: [f32; 3],
    lut: &Lut3d,
    source: Contributor,
    space: LutColourSpace,
    white: f64,
) -> [f32; 3] {
    let nits = source_nits(code, source, white);
    let signal = to_space(nits, space, white).map(|value| value as f32);
    let output = lut.apply(signal).map(f64::from);
    source_code(from_space(output, space, white), source, space, white)
}

fn source_nits(code: [f32; 3], source: Contributor, white: f64) -> Rgb {
    match source {
        Contributor::Pq => code.map(|value| pq_eotf(f64::from(value))),
        Contributor::Hlg => hlg_signal_to_display_nits(code.map(f64::from)),
        Contributor::Sdr => apply(
            rec709_to_rec2020(),
            code.map(|value| eotf(f64::from(value)) * white),
        ),
        Contributor::Srgb => apply(
            rec709_to_rec2020(),
            code.map(|value| srgb_eotf(f64::from(value)) * white),
        ),
        Contributor::DisplayP3 => apply(
            display_p3_to_rec2020(),
            code.map(|value| srgb_eotf(f64::from(value)) * white),
        ),
        Contributor::Composite => code.map(|value| f64::from(value) * WORKING_WHITE_NITS),
    }
}

fn source_code(nits: Rgb, source: Contributor, space: LutColourSpace, white: f64) -> [f32; 3] {
    match source {
        Contributor::Pq => nits.map(|nit| pq_oetf(nit) as f32),
        Contributor::Hlg => hlg_display_nits_to_signal(nits).map(|value| value as f32),
        Contributor::Sdr => apply(rec2020_to_rec709(), nits).map(|nit| oetf(nit / white) as f32),
        Contributor::Srgb => {
            apply(rec2020_to_rec709(), nits).map(|nit| srgb_oetf(nit / white) as f32)
        }
        Contributor::Composite => nits.map(|nit| (nit / WORKING_WHITE_NITS) as f32),
        Contributor::DisplayP3 => to_space(nits, space, white).map(|value| value as f32),
    }
}

fn srgb_oetf(linear: f64) -> f64 {
    if linear <= 0.003_130_8 {
        12.92 * linear
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    }
}

fn to_space(nits: Rgb, space: LutColourSpace, white: f64) -> Rgb {
    match space {
        LutColourSpace::Rec709 => apply(rec2020_to_rec709(), nits).map(|nit| oetf(nit / white)),
        LutColourSpace::Pq => nits.map(pq_oetf),
        LutColourSpace::Hlg => hlg_display_nits_to_signal(nits),
    }
}

fn from_space(signal: Rgb, space: LutColourSpace, white: f64) -> Rgb {
    match space {
        LutColourSpace::Rec709 => {
            apply(rec709_to_rec2020(), signal.map(|value| eotf(value) * white))
        }
        LutColourSpace::Pq => signal.map(pq_eotf),
        LutColourSpace::Hlg => hlg_signal_to_display_nits(signal),
    }
}
