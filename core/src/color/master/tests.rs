use super::*;
use crate::color::hdr::{hlg_signal_to_display_nits, pq_eotf, pq_oetf};
use crate::model::{ColourTransfer, LutColourSpace, PreMapping};
use crate::render::{Lut3d, LutDomain};

fn identity_lut() -> Lut3d {
    let size = 2;
    let mut rgb = Vec::new();
    for blue in 0..size {
        for green in 0..size {
            for red in 0..size {
                rgb.extend([red, green, blue].map(|index| index as f32));
            }
        }
    }
    Lut3d {
        size,
        rgb,
        domain: LutDomain::UNIT,
    }
}

fn sdr_to(master: Master, transfer: ColourTransfer, code: f32) -> [f32; 3] {
    let composite = to_composite(Contributor::Sdr, master, [code; 3], PreMapping::default());
    encode_composite(master, transfer, composite)
}

#[test]
fn sdr_neutrals_round_trip_exactly_in_the_sdr_master() {
    for code in [0.0_f32, 0.2, 0.5, 0.8, 1.0] {
        let out = sdr_to(Master::Sdr, ColourTransfer::Sdr, code);
        assert!(out.iter().all(|value| (value - code).abs() < 1e-5));
    }
}

#[test]
fn sdr_white_becomes_203_nits_in_pq_and_hlg_masters() {
    let pq = sdr_to(Master::Pq, ColourTransfer::Pq, 1.0);
    assert!((f64::from(pq[0]) - pq_oetf(203.0)).abs() < 1e-5);
    let hlg = sdr_to(Master::Hlg, ColourTransfer::Hlg, 1.0);
    let reference = hlg_display_nits_to_signal_of(203.0);
    assert!((f64::from(hlg[0]) - reference).abs() < 1e-4);
    assert!((f64::from(pq[0]) - f64::from(hlg[0])).abs() > 0.1);
}

fn hlg_display_nits_to_signal_of(nits: f64) -> f64 {
    crate::color::hdr::hlg_display_nits_to_signal([nits; 3])[0]
}

#[test]
fn a_pq_patch_at_1000_nits_survives_a_pq_master_unchanged() {
    let code = pq_oetf(1000.0) as f32;
    let composite = to_composite(
        Contributor::Pq,
        Master::Pq,
        [code; 3],
        PreMapping::default(),
    );
    let out = encode_composite(Master::Pq, ColourTransfer::Pq, composite);
    assert!(
        out.iter()
            .all(|value| (f64::from(*value) - 0.751_827).abs() < 1e-4)
    );
}

#[test]
fn a_pq_patch_above_the_target_peak_survives_a_pq_master_unchanged() {
    let nits = 2_000.0;
    let composite = to_composite(
        Contributor::Pq,
        Master::Pq,
        [pq_oetf(nits) as f32; 3],
        PreMapping::default(),
    );
    let out = encode_composite(Master::Pq, ColourTransfer::Pq, composite);
    assert!(
        out.iter()
            .all(|value| (f64::from(*value) - pq_oetf(nits)).abs() < 1e-5)
    );
}

#[test]
fn an_hlg_patch_at_peak_survives_an_hlg_master_unchanged() {
    let composite = to_composite(
        Contributor::Hlg,
        Master::Hlg,
        [1.0; 3],
        PreMapping::default(),
    );
    let out = encode_composite(Master::Hlg, ColourTransfer::Hlg, composite);
    assert!(out.iter().all(|value| (value - 1.0).abs() < 1e-5));
}

#[test]
fn pq_diffuse_white_maps_toward_sdr_white_and_stays_neutral() {
    let code = pq_oetf(203.0) as f32;
    let composite = to_composite(
        Contributor::Pq,
        Master::Sdr,
        [code; 3],
        PreMapping::default(),
    );
    let out = encode_composite(Master::Sdr, ColourTransfer::Sdr, composite);
    assert!(out[0] > 0.97 && out[0] < 1.0);
    assert!((out[0] - out[1]).abs() < 1e-5 && (out[1] - out[2]).abs() < 1e-5);
}

#[test]
fn hlg_seventy_five_percent_signal_is_diffuse_white_at_the_reference_display() {
    let nits = hlg_signal_to_display_nits([0.75; 3])[0];
    assert!((nits - 203.0).abs() < 1.0);
    let composite = to_composite(
        Contributor::Hlg,
        Master::Hlg,
        [0.75; 3],
        PreMapping::default(),
    );
    assert!((composite[0] - 0.203).abs() < 0.002);
}

#[test]
fn cross_master_delivery_matches_absolute_diffuse_white_references() {
    let sdr_master = to_composite(
        Contributor::Sdr,
        Master::Sdr,
        [1.0; 3],
        PreMapping::default(),
    );
    let sdr_to_pq = encode_composite(Master::Sdr, ColourTransfer::Pq, sdr_master);
    let sdr_to_hlg = encode_composite(Master::Sdr, ColourTransfer::Hlg, sdr_master);
    assert!((pq_eotf(f64::from(sdr_to_pq[0])) - 203.0).abs() < 0.1);
    assert!((hlg_signal_to_display_nits(sdr_to_hlg.map(f64::from))[0] - 203.0).abs() < 0.1);

    let pq_master = to_composite(
        Contributor::Pq,
        Master::Pq,
        [pq_oetf(203.0) as f32; 3],
        PreMapping::default(),
    );
    let pq_to_hlg = encode_composite(Master::Pq, ColourTransfer::Hlg, pq_master);
    assert!((hlg_signal_to_display_nits(pq_to_hlg.map(f64::from))[0] - 203.0).abs() < 0.1);

    let hlg_master = to_composite(
        Contributor::Hlg,
        Master::Hlg,
        [0.75; 3],
        PreMapping::default(),
    );
    let hlg_to_pq = encode_composite(Master::Hlg, ColourTransfer::Pq, hlg_master);
    assert!((pq_eotf(f64::from(hlg_to_pq[0])) - 203.0).abs() < 1.0);

    let hdr_to_sdr = encode_composite(Master::Pq, ColourTransfer::Sdr, pq_master);
    let mapped_white = 1.0 - 0.1 / 3.0_f64.sqrt();
    let expected_sdr = crate::color::rec709::oetf(mapped_white);
    assert!((f64::from(hdr_to_sdr[0]) - expected_sdr).abs() < 1e-5);
}

#[test]
fn v2_tone_map_is_monotonic_bounded_and_neutral() {
    let mut previous = -1.0_f64;
    for step in 0..=400 {
        let nits = f64::from(step) * 25.0;
        let out = hdr_to_sdr_v2([nits; 3], V2_DEFAULT_KNEE);
        assert!(out[0] >= previous - 1e-9);
        assert!(out[0] <= SDR_WHITE_NITS + 1e-9);
        assert!((out[0] - out[1]).abs() < 1e-6 && (out[1] - out[2]).abs() < 1e-6);
        previous = out[0];
    }
}

#[test]
fn v2_maps_diffuse_white_below_sdr_white_so_highlights_stay_distinct() {
    let white = hdr_to_sdr_v2([DIFFUSE_WHITE_NITS; 3], V2_DEFAULT_KNEE)[0];
    let peak = hdr_to_sdr_v2([PEAK_NITS; 3], V2_DEFAULT_KNEE)[0];
    assert!(white > 90.0 && white < SDR_WHITE_NITS);
    assert!(peak > white && peak <= SDR_WHITE_NITS);
}

#[test]
fn pq_superwhite_is_identity_to_the_target_peak_and_bounded_above_it() {
    let below = pq_superwhite([800.0; 3]);
    assert!((below[0] - 800.0).abs() < 1e-6);
    let above = pq_superwhite([4000.0; 3])[0];
    assert!(above > PEAK_NITS && above < 4000.0);
}

#[test]
fn an_identity_look_lut_in_pq_space_leaves_the_creative_code_unchanged() {
    let code = [0.2_f32, 0.5, 0.8];
    let out = look_in_space(code, &identity_lut(), LutColourSpace::Pq, SDR_WHITE_NITS);
    assert!(
        out.iter()
            .zip(code)
            .all(|(value, expected)| (value - expected).abs() < 1e-4)
    );
}

#[test]
fn an_identity_look_lut_in_hlg_space_leaves_hdr_master_codes_unchanged() {
    let code = [0.3_f32, 0.6, 0.9];
    let out = look_in_space(
        code,
        &identity_lut(),
        LutColourSpace::Hlg,
        DIFFUSE_WHITE_NITS,
    );
    assert!(
        out.iter()
            .zip(code)
            .all(|(value, expected)| (value - expected).abs() < 1e-3)
    );
}
