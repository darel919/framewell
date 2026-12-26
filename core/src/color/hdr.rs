use super::gamut::{Rgb, apply, rec2020_to_rec709};
use super::rec709::display;
use crate::model::{ColourTags, ColourTransfer};

pub const REFERENCE_WHITE_NITS: f64 = 203.0;
const HLG_PEAK_NITS: f64 = 1000.0;
const HLG_SYSTEM_GAMMA: f64 = 1.2;
const HLG_A: f64 = 0.178_832_77;
const HLG_B: f64 = 0.284_668_92;
const HLG_C: f64 = 0.559_910_73;
const PQ_PEAK_NITS: f64 = 10_000.0;
const PQ_M1: f64 = 2610.0 / 16384.0;
const PQ_M2: f64 = 2523.0 / 32.0;
const PQ_C1: f64 = 3424.0 / 4096.0;
const PQ_C2: f64 = 2413.0 / 128.0;
const PQ_C3: f64 = 2392.0 / 128.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hdr {
    Hlg,
    Pq,
}

impl Hdr {
    pub fn of(tags: Option<ColourTags>) -> Option<Self> {
        Self::of_transfer(tags?.transfer)
    }

    pub fn of_transfer(transfer: ColourTransfer) -> Option<Self> {
        match transfer {
            ColourTransfer::Hlg => Some(Self::Hlg),
            ColourTransfer::Pq => Some(Self::Pq),
            _ => None,
        }
    }
}

pub fn to_rec709(hdr: Hdr, signal: [f32; 3]) -> [f32; 3] {
    let signal = signal.map(|channel| f64::from(channel).clamp(0.0, 1.0));
    let nits = match hdr {
        Hdr::Hlg => hlg_display(signal),
        Hdr::Pq => signal.map(pq_eotf),
    };
    let relative = nits.map(|value| value / REFERENCE_WHITE_NITS);
    display(apply(rec2020_to_rec709(), relative)).map(|channel| channel as f32)
}

fn hlg_display(signal: Rgb) -> Rgb {
    let scene = signal.map(hlg_inverse_oetf);
    let luminance = 0.2627 * scene[0] + 0.6780 * scene[1] + 0.0593 * scene[2];
    let gain = HLG_PEAK_NITS * luminance.max(0.0).powf(HLG_SYSTEM_GAMMA - 1.0);
    scene.map(|channel| gain * channel)
}

fn hlg_inverse_oetf(signal: f64) -> f64 {
    if signal <= 0.5 {
        signal * signal / 3.0
    } else {
        (((signal - HLG_C) / HLG_A).exp() + HLG_B) / 12.0
    }
}

fn pq_eotf(signal: f64) -> f64 {
    let power = signal.powf(1.0 / PQ_M2);
    let ratio = (power - PQ_C1).max(0.0) / (PQ_C2 - PQ_C3 * power);
    PQ_PEAK_NITS * ratio.powf(1.0 / PQ_M1)
}
