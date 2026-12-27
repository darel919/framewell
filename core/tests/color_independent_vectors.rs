use framewell_core::color::gamut::{self, apply};
use framewell_core::color::hdr::{
    Hdr, hlg_eotf, hlg_oetf, hlg_signal_to_display_nits, pq_eotf, pq_oetf, to_rec709_v1,
};
use framewell_core::color::master::{Master, encode_composite};
use framewell_core::color::rec709::{eotf, oetf};
use framewell_core::color::reference::{
    self, HdrInput, SignalMatrix, SignalRange, decode_chroma, decode_signal, quantize_signal,
};
use framewell_core::model::ColourTransfer;

const TOLERANCE: f64 = 1e-6;

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= TOLERANCE,
        "{actual} != {expected} within {TOLERANCE}"
    );
}

fn assert_rgb_close(actual: [f64; 3], expected: [f64; 3]) {
    for (actual, expected) in actual.into_iter().zip(expected) {
        assert_close(actual, expected);
    }
}

fn assert_code(actual: Option<f64>, expected: f64) {
    assert_close(actual.expect("the code is in range"), expected);
}

#[test]
fn rec709_transfer_matches_analytic_vectors() {
    for (linear, code) in [
        (0.0031308, 0.0140886),
        (0.018, 0.0812479440351),
        (0.18, 0.409007728864),
        (0.5, 0.705515089922),
        (0.75, 0.866551095546),
        (1.0, 1.0),
    ] {
        assert_close(oetf(linear), code);
        assert_close(reference::reference_rec709_oetf(linear), code);
    }
    for (code, linear) in [
        (0.081, 0.0179450233667),
        (0.18, 0.0475229462453),
        (0.5, 0.259589400506),
        (0.75, 0.563522299243),
        (1.0, 1.0),
    ] {
        assert_close(eotf(code), linear);
        assert_close(reference::reference_rec709_eotf(code), linear);
    }
}

#[test]
fn pq_matches_st2084_analytic_vectors() {
    for (nits, code) in [
        (100.0, 0.508078421517395),
        (203.0, 0.580688881041608),
        (1_000.0, 0.751827096247042),
        (4_000.0, 0.902572393310941),
    ] {
        assert_close(pq_oetf(nits), code);
        assert_close(reference::pq_oetf(nits), code);
        assert_close(pq_eotf(code), nits);
        assert_close(reference::pq_eotf(code), nits);
    }
}

#[test]
fn hlg_matches_bt2100_analytic_vectors() {
    assert_close(hlg_oetf(1.0 / 12.0), 0.5);
    assert_close(reference::hlg_oetf(1.0 / 12.0), 0.5);
    let scene = hlg_eotf(0.75);
    assert_close(scene, 0.2649625597864);
    assert_close(reference::hlg_eotf(0.75), 0.2649625597864);
    assert_rgb_close(hlg_signal_to_display_nits([0.75; 3]), [203.152145354; 3]);
    assert_rgb_close(
        reference::hlg_ootf([scene; 3], 1_000.0, 1.2),
        [203.152145354; 3],
    );
}

#[test]
fn bt2020_to_bt709_matrix_matches_analytic_vectors() {
    let matrix = gamut::rec2020_to_rec709();
    for (input, expected) in [
        (
            [1.0, 0.0, 0.0],
            [1.66049100211, -0.124550474522, -0.0181507633549],
        ),
        (
            [0.0, 1.0, 0.0],
            [-0.587641138789, 1.13289989713, -0.100578898008],
        ),
        (
            [0.0, 0.0, 1.0],
            [-0.0728498633199, -0.00834942260437, 1.11872966136],
        ),
        (
            [0.4, 0.2, 0.7],
            [0.495673268762, 0.170915193793, 0.755734678010],
        ),
    ] {
        assert_rgb_close(apply(matrix, input), expected);
        assert_rgb_close(reference::linear_bt2020_to_bt709(input), expected);
    }
}

#[test]
fn encoded_luma_uses_the_published_weights_and_quantizes_to_8_bits() {
    assert_close(
        reference::encoded_luma([1.0, 0.0, 0.0], SignalMatrix::Bt709),
        0.2126,
    );
    assert_close(
        reference::encoded_luma([0.0, 1.0, 0.0], SignalMatrix::Bt709),
        0.7152,
    );
    assert_close(
        reference::encoded_luma([0.0, 0.0, 1.0], SignalMatrix::Bt709),
        0.0722,
    );
    assert_close(
        reference::encoded_luma([1.0, 0.0, 0.0], SignalMatrix::Bt2020Ncl),
        0.2627,
    );
    assert_close(
        reference::encoded_luma([0.0, 1.0, 0.0], SignalMatrix::Bt2020Ncl),
        0.678,
    );
    assert_close(
        reference::encoded_luma([0.0, 0.0, 1.0], SignalMatrix::Bt2020Ncl),
        0.0593,
    );
    assert_eq!(quantize_signal(0.2126, 8, SignalRange::Full), Some(54));
    assert_eq!(quantize_signal(0.7152, 8, SignalRange::Full), Some(182));
    assert_eq!(quantize_signal(0.0722, 8, SignalRange::Full), Some(18));
}

#[test]
fn limited_and_full_range_neutrals_decode_to_nominal_endpoints() {
    assert_code(decode_signal(16, 8, SignalRange::Limited), 0.0);
    assert_code(decode_signal(235, 8, SignalRange::Limited), 1.0);
    assert_code(decode_chroma(128, 8, SignalRange::Limited), 0.0);
    assert_code(decode_signal(64, 10, SignalRange::Limited), 0.0);
    assert_code(decode_signal(940, 10, SignalRange::Limited), 1.0);
    assert_code(decode_chroma(512, 10, SignalRange::Limited), 0.0);
    assert_code(decode_signal(0, 10, SignalRange::Full), 0.0);
    assert_code(decode_signal(1023, 10, SignalRange::Full), 1.0);
}

#[test]
fn pq_sdr_conversion_and_master_encode_match_analytic_vectors() {
    let pq_203 = pq_oetf(203.0);
    assert_rgb_close(
        to_rec709_v1(Hdr::Pq, [pq_203 as f32; 3]).map(f64::from),
        [0.949109896397; 3],
    );
    assert_rgb_close(
        reference::hdr_to_sdr_v1(HdrInput::Pq, [pq_203; 3]),
        [0.949109896397; 3],
    );
    assert_rgb_close(
        encode_composite(Master::Pq, ColourTransfer::Pq, [203.0 / 1000.0; 3]).map(f64::from),
        [0.580688881042; 3],
    );
}

#[test]
fn equal_coverage_of_0_and_100_nits_blends_to_50_nits_in_linear_light() {
    assert_rgb_close(
        reference::linear_blend([0.0; 3], [100.0; 3], 0.5),
        [50.0; 3],
    );
}
