use super::gamut::{Rgb, apply, rec2020_to_rec709};
use super::master::{SDR_WHITE_NITS, V2_DEFAULT_KNEE, hdr_to_sdr_v2};
use super::rec709::{display, oetf};
use super::transfer_constants::{
    HLG_A, HLG_B, HLG_C, HLG_SYSTEM_GAMMA, LUMA_2020, PEAK_NITS, PQ_C1, PQ_C2, PQ_C3, PQ_M1, PQ_M2,
    PQ_PEAK_NITS,
};
use crate::model::{ColourTags, ColourTransfer};

pub const REFERENCE_WHITE_NITS: f64 = 203.0;
pub const HDR_TO_SDR_V1_DIFFUSE_WHITE_NITS: f64 = 203.0;
pub const HDR_TO_SDR_V1_HLG_PEAK_NITS: f64 = PEAK_NITS;
pub const HDR_TO_SDR_V1_PQ_PEAK_NITS: f64 = PQ_PEAK_NITS;
pub const HDR_TO_SDR_V1_ROLL_OFF_START: f64 = 0.8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Hdr {
    Hlg,
    Pq,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HdrToSdrVersion {
    V1,
    V2,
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
    to_rec709_versioned(HdrToSdrVersion::V1, hdr, signal)
}

pub fn to_rec709_versioned(version: HdrToSdrVersion, hdr: Hdr, signal: [f32; 3]) -> [f32; 3] {
    match version {
        HdrToSdrVersion::V1 => to_rec709_v1(hdr, signal),
        HdrToSdrVersion::V2 => to_rec709_v2(hdr, signal),
    }
}

pub fn to_rec709_v2(hdr: Hdr, signal: [f32; 3]) -> [f32; 3] {
    let signal = signal.map(|channel| finite_unit(f64::from(channel)));
    let nits = match hdr {
        Hdr::Hlg => hlg_signal_to_display_nits(signal),
        Hdr::Pq => signal.map(pq_eotf),
    };
    let sdr = hdr_to_sdr_v2(nits, V2_DEFAULT_KNEE).map(|nit| nit / SDR_WHITE_NITS);
    apply(rec2020_to_rec709(), sdr).map(|linear| oetf(linear.clamp(0.0, 1.0)) as f32)
}

pub fn to_rec709_v1(hdr: Hdr, signal: [f32; 3]) -> [f32; 3] {
    let signal = signal.map(|channel| finite_unit(f64::from(channel)));
    let nits = match hdr {
        Hdr::Hlg => hlg_signal_to_display_nits(signal),
        Hdr::Pq => signal.map(pq_eotf),
    };
    let relative = nits.map(|value| value / HDR_TO_SDR_V1_DIFFUSE_WHITE_NITS);
    display(apply(rec2020_to_rec709(), relative)).map(|channel| channel as f32)
}

pub fn pq_eotf(signal: f64) -> f64 {
    let signal = finite_unit(signal);
    let power = signal.powf(1.0 / PQ_M2);
    let ratio = (power - PQ_C1).max(0.0) / (PQ_C2 - PQ_C3 * power);
    HDR_TO_SDR_V1_PQ_PEAK_NITS * ratio.powf(1.0 / PQ_M1)
}

pub fn pq_oetf(nits: f64) -> f64 {
    let nits =
        finite_nonnegative(nits).min(HDR_TO_SDR_V1_PQ_PEAK_NITS) / HDR_TO_SDR_V1_PQ_PEAK_NITS;
    let power = nits.powf(PQ_M1);
    ((PQ_C1 + PQ_C2 * power) / (1.0 + PQ_C3 * power)).powf(PQ_M2)
}

pub fn hlg_oetf(scene_linear: f64) -> f64 {
    let light = finite_nonnegative(scene_linear);
    if light <= 1.0 / 12.0 {
        (3.0 * light).sqrt()
    } else {
        HLG_A * (12.0 * light - HLG_B).ln() + HLG_C
    }
}

pub fn hlg_eotf(signal: f64) -> f64 {
    let signal = finite_unit(signal);
    if signal <= 0.5 {
        signal * signal / 3.0
    } else {
        (((signal - HLG_C) / HLG_A).exp() + HLG_B) / 12.0
    }
}

pub fn hlg_scene_to_display_nits(scene_linear: Rgb) -> Rgb {
    let scene_linear = scene_linear.map(finite_nonnegative);
    let luminance = luma_2020(scene_linear);
    if luminance == 0.0 {
        return [0.0; 3];
    }
    let scale = HDR_TO_SDR_V1_HLG_PEAK_NITS * luminance.powf(HLG_SYSTEM_GAMMA - 1.0);
    scene_linear.map(|channel| channel * scale)
}

pub fn hlg_display_nits_to_scene(display_nits: Rgb) -> Rgb {
    let display_nits = display_nits.map(finite_nonnegative);
    let luminance = luma_2020(display_nits);
    if luminance == 0.0 {
        return [0.0; 3];
    }
    let scene_luminance = (luminance / HDR_TO_SDR_V1_HLG_PEAK_NITS).powf(1.0 / HLG_SYSTEM_GAMMA);
    let scale = HDR_TO_SDR_V1_HLG_PEAK_NITS * scene_luminance.powf(HLG_SYSTEM_GAMMA - 1.0);
    display_nits.map(|channel| channel / scale)
}

pub fn hlg_signal_to_display_nits(signal: Rgb) -> Rgb {
    hlg_scene_to_display_nits(signal.map(hlg_eotf))
}

pub fn hlg_display_nits_to_signal(display_nits: Rgb) -> Rgb {
    hlg_display_nits_to_scene(display_nits).map(hlg_oetf)
}

fn luma_2020([red, green, blue]: Rgb) -> f64 {
    LUMA_2020[0] * red + LUMA_2020[1] * green + LUMA_2020[2] * blue
}

fn finite_unit(value: f64) -> f64 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn finite_nonnegative(value: f64) -> f64 {
    if !value.is_finite() {
        0.0
    } else {
        value.max(0.0)
    }
}
