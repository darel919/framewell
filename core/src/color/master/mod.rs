mod contributor;
mod encode;
mod lut_space;
mod space;
mod tone;

#[cfg(test)]
mod tests;

#[cfg(target_os = "android")]
pub(crate) fn gpu_exposure(stops: f32) -> f32 {
    contributor::exposure_gain(stops) as f32
}

pub(crate) use contributor::exposed_hdr_nits;
pub(crate) use encode::{sdr_linear, simulate_target};
pub(crate) use tone::{hdr_shoulder_unfitted, hdr_to_sdr_unfitted, luma_2020};

pub use contributor::{Contributor, sdr_composite, to_composite};
pub use encode::{encode_composite, preview_composite};
pub use lut_space::{convert_in_space, look_in_space};
pub use space::{DIFFUSE_WHITE_NITS, Master, PEAK_NITS, SDR_WHITE_NITS};
pub use tone::{
    V2_DEFAULT_KNEE, exp_shoulder, fit_to_range, hdr_to_sdr_v2, highlight_knee, hlg_superwhite,
    pq_superwhite,
};
