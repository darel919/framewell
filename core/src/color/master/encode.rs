use super::space::{Master, SDR_WHITE_NITS};
use super::tone::{V2_DEFAULT_KNEE, hdr_to_sdr_v2, hlg_superwhite, pq_superwhite};
use crate::color::gamut::{Rgb, apply, rec2020_to_rec709};
use crate::color::hdr::{Hdr, hlg_display_nits_to_signal, pq_oetf, to_rec709_v2};
use crate::color::rec709::oetf;
use crate::color::transfer_constants::WORKING_WHITE_NITS;
use crate::model::ColourTransfer;

pub fn encode_composite(sequence: Master, transfer: ColourTransfer, composite: Rgb) -> [f32; 3] {
    let code = match transfer {
        ColourTransfer::Pq => pq_code(composite),
        ColourTransfer::Hlg => hlg_code(composite),
        ColourTransfer::Sdr | ColourTransfer::Other => sdr_code(sequence, composite),
    };
    code.map(|value| value as f32)
}

pub fn preview_composite(master: Master, composite: Rgb) -> [f32; 3] {
    let transfer = match master {
        Master::Sdr => ColourTransfer::Sdr,
        Master::Pq => ColourTransfer::Pq,
        Master::Hlg => ColourTransfer::Hlg,
    };
    simulate_target(transfer, encode_composite(master, transfer, composite))
}

pub(crate) fn simulate_target(transfer: ColourTransfer, code: [f32; 3]) -> [f32; 3] {
    Hdr::of_transfer(transfer).map_or(code, |hdr| to_rec709_v2(hdr, code))
}

fn working_nits(composite: Rgb) -> Rgb {
    composite.map(|value| value * WORKING_WHITE_NITS)
}

fn pq_code(composite: Rgb) -> Rgb {
    pq_superwhite(working_nits(composite)).map(pq_oetf)
}

fn hlg_code(composite: Rgb) -> Rgb {
    hlg_display_nits_to_signal(hlg_superwhite(working_nits(composite)))
}

fn sdr_code(sequence: Master, composite: Rgb) -> Rgb {
    sdr_linear(sequence, composite).map(|linear| oetf(linear.clamp(0.0, 1.0)))
}

pub(crate) fn sdr_linear(sequence: Master, composite: Rgb) -> Rgb {
    let relative = match sequence {
        Master::Sdr => working_nits(composite).map(|nit| nit / SDR_WHITE_NITS),
        Master::Pq | Master::Hlg => {
            hdr_to_sdr_v2(working_nits(composite), V2_DEFAULT_KNEE).map(|nit| nit / SDR_WHITE_NITS)
        }
    };
    apply(rec2020_to_rec709(), relative)
}
