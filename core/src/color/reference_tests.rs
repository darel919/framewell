use super::{
    HDR_TO_SDR_V1_HLG_PEAK_NITS, HDR_TO_SDR_V1_HLG_SYSTEM_GAMMA,
    HDR_TO_SDR_V1_REFERENCE_WHITE_NITS, HdrInput, SignalMatrix, encoded_luma, encoded_ycbcr,
    hdr_to_sdr_v1, hlg_eotf, hlg_inverse_ootf, hlg_oetf, hlg_ootf, linear_blend, linear_luminance,
    pq_eotf, pq_oetf, reference_rec709_eotf,
};

fn assert_rgb_close(actual: [f64; 3], expected: [f64; 3]) {
    for (actual, expected) in actual.into_iter().zip(expected) {
        assert!((actual - expected).abs() <= 1e-12, "{actual} != {expected}");
    }
}

#[test]
fn encoded_ycbcr_primaries_match_independent_rec709_and_bt2020_vectors() {
    let primaries = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let vectors = [
        (
            SignalMatrix::Bt709,
            [
                [0.2126, -0.114572106057340, 0.5],
                [0.7152, -0.385427893942660, -0.454152908305817],
                [0.0722, 0.5, -0.045847091694183],
            ],
        ),
        (
            SignalMatrix::Bt2020Ncl,
            [
                [0.2627, -0.139630062719252, 0.5],
                [0.6780, -0.360369937280748, -0.459785704597857],
                [0.0593, 0.5, -0.040214295402143],
            ],
        ),
    ];

    for (matrix, expected) in vectors {
        for (rgb, expected) in primaries.into_iter().zip(expected) {
            assert_rgb_close(encoded_ycbcr(rgb, matrix), expected);
        }
    }
}

#[test]
fn encoded_signal_luma_is_distinct_from_linear_luminance() {
    let encoded_gray = [0.5; 3];
    let encoded_y = encoded_luma(encoded_gray, SignalMatrix::Bt709);
    let linear_gray = reference_rec709_eotf(0.5);
    let luminance = linear_luminance([linear_gray; 3], SignalMatrix::Bt709);

    assert!((encoded_y - 0.5).abs() <= 1e-12);
    assert!((luminance - 0.259589400506).abs() <= 1e-12);
    assert!((encoded_y - luminance).abs() > 0.2);
}

#[test]
fn non_finite_and_negative_signals_yield_finite_reference_outputs() {
    let hostile = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, 0.0];
    for value in hostile {
        assert!(pq_eotf(value).is_finite(), "pq_eotf({value})");
        assert!(pq_oetf(value).is_finite(), "pq_oetf({value})");
        assert!(hlg_oetf(value).is_finite(), "hlg_oetf({value})");
        assert!(hlg_eotf(value).is_finite(), "hlg_eotf({value})");
        assert!(linear_blend([0.0; 3], [100.0; 3], value)[0].is_finite());
        let rgb = [value; 3];
        assert!(
            hlg_ootf(
                rgb,
                HDR_TO_SDR_V1_HLG_PEAK_NITS,
                HDR_TO_SDR_V1_HLG_SYSTEM_GAMMA
            )
            .iter()
            .all(|channel| channel.is_finite())
        );
        assert!(
            hlg_inverse_ootf(
                rgb,
                HDR_TO_SDR_V1_HLG_PEAK_NITS,
                HDR_TO_SDR_V1_HLG_SYSTEM_GAMMA
            )
            .iter()
            .all(|channel| channel.is_finite())
        );
        assert!(
            hdr_to_sdr_v1(HdrInput::Pq, rgb)
                .iter()
                .all(|channel| channel.is_finite())
        );
        assert!(
            hdr_to_sdr_v1(HdrInput::Hlg, rgb)
                .iter()
                .all(|channel| channel.is_finite())
        );
    }
}

#[test]
fn near_black_display_light_inverts_to_zero_without_dividing_by_an_underflowed_scale() {
    let smallest_subnormal = f64::from_bits(1);
    assert_eq!(
        hlg_inverse_ootf(
            [smallest_subnormal; 3],
            HDR_TO_SDR_V1_HLG_PEAK_NITS,
            HDR_TO_SDR_V1_HLG_SYSTEM_GAMMA
        ),
        [0.0; 3]
    );
    for level in [1e-300, 1e-200, 1e-30] {
        let scene = hlg_inverse_ootf(
            [level; 3],
            HDR_TO_SDR_V1_HLG_PEAK_NITS,
            HDR_TO_SDR_V1_HLG_SYSTEM_GAMMA,
        );
        assert!(
            scene
                .iter()
                .all(|channel| channel.is_finite() && *channel > 0.0),
            "{level}: {scene:?}"
        );
    }
}

#[test]
fn hdr_to_sdr_v1_keeps_hue_order_and_distinct_highlights_on_a_fixed_chromaticity() {
    let chromaticity = [1.0, 0.5, 0.2];
    let mut previous_red = f64::NEG_INFINITY;
    for scale in [0.001, 0.01, 0.05, 0.1, 0.3, 0.6, 1.0, 1.5, 2.0] {
        let nits = chromaticity.map(|channel| channel * scale * HDR_TO_SDR_V1_REFERENCE_WHITE_NITS);
        let output = hdr_to_sdr_v1(HdrInput::Pq, nits.map(pq_oetf));
        assert!(
            output[0] >= output[1] && output[1] >= output[2],
            "hue order flipped at scale {scale}: {output:?}"
        );
        assert!(
            output[0] > previous_red,
            "highlight did not step up at scale {scale}"
        );
        previous_red = output[0];
    }
}
