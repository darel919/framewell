use super::contributor::Contributor;
use crate::color::gamut::{Rgb, apply, rec709_to_rec2020, rec2020_to_rec709};
use crate::color::headroom::{
    hlg_to_nits as hlg_signal_to_display_nits, nits_to_hlg as hlg_display_nits_to_signal,
    pq_decode as pq_eotf, pq_encode as pq_oetf,
};
use crate::color::rec709::{eotf, oetf};
use crate::model::LutColourSpace;
use crate::render::Lut3d;

pub fn look_in_space(code: [f32; 3], lut: &Lut3d, space: LutColourSpace, white: f64) -> [f32; 3] {
    if space == LutColourSpace::Rec709 {
        return lut.apply_look(code);
    }
    let nits = source_nits(code, Contributor::Sdr, white);
    let signal = to_space(nits, space).map(|value| value as f32);
    let bounded = lut.domain.bounded(signal);
    let input = from_space(bounded.map(f64::from), space);
    let output = from_space(lut.apply(signal).map(f64::from), space);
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
    if space != LutColourSpace::Rec709 && source.is_encoded() {
        round_trip(code, lut, source, space, white)
    } else {
        lut.apply(code)
    }
}

fn round_trip(
    code: [f32; 3],
    lut: &Lut3d,
    source: Contributor,
    space: LutColourSpace,
    white: f64,
) -> [f32; 3] {
    let nits = source_nits(code, source, white);
    let signal = to_space(nits, space).map(|value| value as f32);
    let output_nits = from_space(lut.apply(signal).map(f64::from), space);
    source_code(output_nits, source, white)
}

fn source_nits(code: [f32; 3], source: Contributor, white: f64) -> Rgb {
    match source {
        Contributor::Pq => code.map(|value| pq_eotf(f64::from(value))),
        Contributor::Hlg => hlg_signal_to_display_nits(code.map(f64::from)),
        _ => apply(
            rec709_to_rec2020(),
            code.map(|value| eotf(f64::from(value)) * white),
        ),
    }
}

fn source_code(nits: Rgb, source: Contributor, white: f64) -> [f32; 3] {
    match source {
        Contributor::Pq => nits.map(|nit| pq_oetf(nit) as f32),
        Contributor::Hlg => hlg_display_nits_to_signal(nits).map(|value| value as f32),
        _ => apply(rec2020_to_rec709(), nits).map(|nit| oetf(nit / white) as f32),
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
