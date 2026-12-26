use super::space::{DIFFUSE_WHITE_NITS, Master, SDR_WHITE_NITS};
use super::tone::{V2_DEFAULT_KNEE, hdr_to_sdr_v2, hlg_superwhite, pq_superwhite};
use crate::color::gamut::{Rgb, apply, rec2020_to_rec709};
use crate::color::hdr::{Hdr, hlg_display_nits_to_signal, pq_oetf, to_rec709_v2};
use crate::color::rec709::oetf;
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
    match master {
        Master::Sdr => encode_composite(master, ColourTransfer::Sdr, composite),
        Master::Pq => to_rec709_v2(Hdr::Pq, pq_code(composite).map(|value| value as f32)),
        Master::Hlg => to_rec709_v2(Hdr::Hlg, hlg_code(composite).map(|value| value as f32)),
    }
}

fn pq_code(composite: Rgb) -> Rgb {
    pq_superwhite(composite.map(|white| white * DIFFUSE_WHITE_NITS)).map(pq_oetf)
}

fn hlg_code(composite: Rgb) -> Rgb {
    let nits = hlg_superwhite(composite.map(|white| white * DIFFUSE_WHITE_NITS));
    hlg_display_nits_to_signal(nits)
}

fn sdr_code(sequence: Master, composite: Rgb) -> Rgb {
    let relative = match sequence {
        Master::Sdr => composite,
        Master::Pq | Master::Hlg => hdr_to_sdr_v2(
            composite.map(|white| white * DIFFUSE_WHITE_NITS),
            V2_DEFAULT_KNEE,
        )
        .map(|nit| nit / SDR_WHITE_NITS),
    };
    apply(rec2020_to_rec709(), relative).map(|linear| oetf(linear.clamp(0.0, 1.0)))
}
