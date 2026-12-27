pub const REVISION: u8 = 1;

use super::gamut::Rgb;
use super::hdr::{hlg_oetf, pq_eotf, pq_oetf};
use super::transfer_constants::{
    HLG_A, HLG_B, HLG_C, HLG_SYSTEM_GAMMA, LUMA_2020, PEAK_NITS, PQ_PEAK_NITS, hlg_extension_slope,
    pq_extension_slope,
};

fn finite(value: f64) -> f64 {
    if value.is_finite() { value } else { 0.0 }
}

pub fn pq_decode(code: f64) -> f64 {
    let code = finite(code);
    let magnitude = code.abs();
    code.signum()
        * if magnitude > 1.0 {
            PQ_PEAK_NITS + (magnitude - 1.0) * pq_extension_slope()
        } else {
            pq_eotf(magnitude)
        }
}

pub fn pq_encode(nits: f64) -> f64 {
    let nits = finite(nits);
    let magnitude = nits.abs();
    nits.signum()
        * if magnitude > PQ_PEAK_NITS {
            1.0 + (magnitude - PQ_PEAK_NITS) / pq_extension_slope()
        } else {
            pq_oetf(magnitude)
        }
}

pub fn hlg_decode(code: f64) -> f64 {
    let code = finite(code);
    let magnitude = code.abs();
    code.signum()
        * if magnitude > 1.0 {
            1.0 + (magnitude - 1.0) * hlg_extension_slope()
        } else if magnitude <= 0.5 {
            magnitude * magnitude / 3.0
        } else {
            (((magnitude - HLG_C) / HLG_A).exp() + HLG_B) / 12.0
        }
}

pub fn hlg_encode(scene: f64) -> f64 {
    let scene = finite(scene);
    let magnitude = scene.abs();
    scene.signum()
        * if magnitude > 1.0 {
            1.0 + (magnitude - 1.0) / hlg_extension_slope()
        } else {
            hlg_oetf(magnitude)
        }
}

fn magnitude_luma(rgb: Rgb) -> f64 {
    rgb.into_iter()
        .zip(LUMA_2020)
        .map(|(v, w)| v.abs() * w)
        .sum()
}

pub fn hlg_to_nits(code: Rgb) -> Rgb {
    let scene = code.map(hlg_decode);
    let luma = magnitude_luma(scene);
    let scale = PEAK_NITS * luma.powf(HLG_SYSTEM_GAMMA - 1.0);
    scene.map(|v| v * scale)
}

pub fn nits_to_hlg(nits: Rgb) -> Rgb {
    let nits = nits.map(finite);
    let luma = magnitude_luma(nits);
    if luma == 0.0 {
        return [0.0; 3];
    }
    let scene_luma = (luma / PEAK_NITS).powf(1.0 / HLG_SYSTEM_GAMMA);
    let scale = PEAK_NITS * scene_luma.powf(HLG_SYSTEM_GAMMA - 1.0);
    nits.map(|v| hlg_encode(v / scale))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hdr_reference_white_and_extended_signed_values_round_trip() {
        assert!((pq_decode(0.580_688_881_041_610_9) - 203.0).abs() < 1e-6);
        assert!((pq_decode(0.751_827_096_247_041) - 1000.0).abs() < 1e-6);
        assert!((hlg_to_nits([0.75; 3])[0] - 203.152_145_937_923).abs() < 1e-6);
        assert!((pq_decode(1.1) - (10_000.0 + 0.1 * pq_extension_slope())).abs() < 1e-7);
        assert!((hlg_decode(1.1) - (1.0 + 0.1 * hlg_extension_slope())).abs() < 1e-7);
        for nits in [[-300.0, 203.0, 20_000.0], [0.0; 3]] {
            let pq = nits.map(pq_encode).map(pq_decode);
            let hlg = hlg_to_nits(nits_to_hlg(nits));
            for axis in 0..3 {
                assert!((pq[axis] - nits[axis]).abs() < 1e-6);
                assert!((hlg[axis] - nits[axis]).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn nonfinite_inputs_do_not_poison_the_composite() {
        assert_eq!(pq_decode(f64::NAN), 0.0);
        assert_eq!(hlg_to_nits([f64::INFINITY; 3]), [0.0; 3]);
        assert_eq!(nits_to_hlg([f64::NAN; 3]), [0.0; 3]);
    }
}
