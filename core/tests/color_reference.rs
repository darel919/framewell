use framewell_core::color::gamut::{self, REC709, REC2020, apply, transform_between};
use framewell_core::color::hdr::{
    Hdr, HdrToSdrVersion, hlg_display_nits_to_signal, hlg_eotf, hlg_oetf,
    hlg_scene_to_display_nits, hlg_signal_to_display_nits, pq_eotf, pq_oetf, to_rec709_versioned,
};
use framewell_core::color::reference::{self as reference, SignalMatrix, SignalRange};
use framewell_core::compositor::Frame;
use framewell_core::render::scope::{analyze_bt2020_signal, analyze_rgba};

fn assert_close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} != {expected} within {tolerance}"
    );
}

fn assert_rgb_close(actual: [f64; 3], expected: [f64; 3], tolerance: f64) {
    for (actual, expected) in actual.into_iter().zip(expected) {
        assert_close(actual, expected, tolerance);
    }
}

#[test]
fn rec709_and_bt2020_luma_weights_drive_encoded_luma_and_scopes() {
    let primaries = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let rec709_expected = [0.2126, 0.7152, 0.0722];
    let bt2020_expected = [0.2627, 0.6780, 0.0593];

    for ((pixel, rec709), bt2020) in primaries
        .into_iter()
        .zip(rec709_expected)
        .zip(bt2020_expected)
    {
        assert_close(
            reference::encoded_luma(pixel, SignalMatrix::Bt709),
            rec709,
            1e-12,
        );
        assert_close(
            reference::encoded_luma(pixel, SignalMatrix::Bt2020Ncl),
            bt2020,
            1e-12,
        );
    }

    let quantized = rec709_expected.map(|luma| {
        reference::quantize_signal(luma, 8, SignalRange::Full)
            .expect("8-bit quantisation is supported")
    });
    assert_eq!(quantized, [54, 182, 18]);
    assert_eq!(
        reference::VECTOR_CHROMA_SITING,
        reference::ChromaSiting::NotApplicable
    );

    let rgba: [u8; 12] = [255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255];
    let scopes = analyze_rgba(3, 1, &rgba).expect("RGB signal fixture matches its dimensions");
    for bin in [54, 182, 18] {
        assert_eq!(scopes.histogram[bin], 1);
    }

    let frame = Frame::from_fn(3, 1, |x, _| {
        let [red, green, blue] = primaries[x];
        [red as f32, green as f32, blue as f32, 1.0]
    });
    let hdr_scopes = analyze_bt2020_signal(&frame);
    for bin in [67, 173, 15] {
        assert_eq!(hdr_scopes.histogram[bin], 1);
    }
}

#[test]
fn rec709_vectorscope_uses_chroma_derived_from_its_luma_weights() {
    let primaries = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let rgba: [u8; 12] = [255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255];
    let scopes = analyze_rgba(3, 1, &rgba).expect("RGB signal fixture matches its dimensions");

    for (index, pixel) in primaries.into_iter().enumerate() {
        let [_, cb, cr] = reference::encoded_ycbcr(pixel, SignalMatrix::Bt709);
        let cb_bin = ((cb + 0.5) * 255.0).round() as usize;
        let cr_bin = ((cr + 0.5) * 255.0).round() as usize;
        assert_eq!(scopes.vectorscope_at(cb_bin, cr_bin), 1, "pixel {index}");
    }
}

#[test]
fn limited_and_full_range_neutrals_decode_to_their_endpoints() {
    for (bit_depth, black, white, centre) in [(8, 16, 235, 128), (10, 64, 940, 512)] {
        assert_eq!(
            reference::decode_signal(black, bit_depth, SignalRange::Limited),
            Some(0.0)
        );
        assert_eq!(
            reference::decode_signal(white, bit_depth, SignalRange::Limited),
            Some(1.0)
        );
        assert_eq!(
            reference::decode_chroma(centre, bit_depth, SignalRange::Limited),
            Some(0.0)
        );
        assert_eq!(
            reference::quantize_signal(0.0, bit_depth, SignalRange::Limited),
            Some(black)
        );
        assert_eq!(
            reference::quantize_signal(1.0, bit_depth, SignalRange::Limited),
            Some(white)
        );
        assert_eq!(
            reference::quantize_chroma(0.0, bit_depth, SignalRange::Limited),
            Some(centre)
        );
    }

    assert_eq!(
        reference::decode_signal(0, 10, SignalRange::Full),
        Some(0.0)
    );
    assert_eq!(
        reference::decode_signal(1023, 10, SignalRange::Full),
        Some(1.0)
    );
}

#[test]
fn pq_matches_st2084_vectors_from_black_to_peak() {
    let vectors = [
        (0.0, 7.309_559_025_784e-7),
        (0.1, 0.062_336_865_663),
        (1.0, 0.149_945_732_100),
        (10.0, 0.299_699_092_421),
        (100.0, 0.508_078_421_517),
        (203.0, 0.580_688_881_042),
        (1000.0, 0.751_827_096_247),
        (4000.0, 0.902_572_393_311),
        (10000.0, 1.0),
    ];
    for (nits, code) in vectors {
        assert_close(reference::pq_oetf(nits), code, 1e-10);
        assert_close(pq_oetf(nits), code, 1e-10);
        assert_close(
            pq_eotf(reference::pq_oetf(nits)),
            nits,
            (1e-9 * nits.max(1.0)).max(1e-6),
        );
    }
    assert_close(
        reference::pq_eotf(reference::pq_oetf(203.0)) / 1000.0,
        0.203,
        1e-12,
    );
    assert_close(
        reference::pq_eotf(reference::pq_oetf(4000.0)) / 1000.0,
        4.0,
        1e-12,
    );
    assert_close(pq_eotf(0.0), 0.0, 1e-12);
    assert_close(pq_eotf(1.0), 10_000.0, 1e-8);
    assert_eq!(
        reference::quantize_signal(reference::pq_oetf(0.0), 10, SignalRange::Full),
        Some(0)
    );
}

#[test]
fn hlg_breakpoint_eotf_and_reference_display_match_independent_vectors() {
    assert_close(hlg_oetf(1.0 / 12.0), 0.5, 1e-12);
    assert_close(hlg_eotf(0.5), 1.0 / 12.0, 1e-12);
    assert_close(hlg_eotf(0.75), 0.264_962_559_786, 1e-10);
    assert_close(reference::hlg_eotf(0.75), 0.264_962_559_786, 1e-10);

    let display = hlg_signal_to_display_nits([0.75; 3]);
    assert_rgb_close(display, [203.152_145_354; 3], 1e-6);
    assert_rgb_close(
        reference::hlg_ootf([hlg_eotf(0.75); 3], 1000.0, 1.2),
        [203.152_145_354; 3],
        1e-6,
    );
    assert_rgb_close(hlg_display_nits_to_signal(display), [0.75; 3], 1e-9);

    let scene = [0.2, 0.4, 0.1];
    assert_rgb_close(
        hlg_scene_to_display_nits(scene),
        reference::hlg_ootf(scene, 1000.0, 1.2),
        1e-9,
    );
    assert_rgb_close(
        reference::hlg_inverse_ootf(reference::hlg_ootf(scene, 1000.0, 1.2), 1000.0, 1.2),
        scene,
        1e-12,
    );
}

#[test]
fn bt2020_to_bt709_matrix_matches_an_independent_derivation() {
    let red = apply(gamut::rec2020_to_rec709(), [1.0, 0.0, 0.0]);
    assert_rgb_close(
        red,
        [1.660_491_002_108, -0.124_550_474_522, -0.018_150_763_355],
        1e-11,
    );

    let input = [0.4, 0.2, 0.7];
    assert_rgb_close(
        apply(gamut::rec2020_to_rec709(), input),
        reference::linear_bt2020_to_bt709(input),
        1e-12,
    );
    assert_eq!(reference::D65_WHITE, [0.3127, 0.3290]);

    assert_rgb_close(
        apply(&transform_between(&REC709, &REC2020), input),
        reference::linear_bt709_to_bt2020(input),
        1e-12,
    );
    let round_trip = apply(
        &transform_between(&REC709, &REC2020),
        apply(gamut::rec2020_to_rec709(), input),
    );
    assert_rgb_close(round_trip, input, 1e-11);
}

#[test]
fn out_of_gamut_linear_values_stay_signed_until_the_display_mapping() {
    let red = apply(gamut::rec2020_to_rec709(), [1.0, 0.0, 0.0]);
    assert!(red[0] > 1.0 && red[1] < 0.0 && red[2] < 0.0);
    assert_rgb_close(reference::linear_bt2020_to_bt709([1.0; 3]), [1.0; 3], 1e-12);

    let display = to_rec709_versioned(HdrToSdrVersion::V1, Hdr::Pq, [0.75, 0.5, 0.25]);
    assert!(
        display
            .iter()
            .all(|channel| channel.is_finite() && (0.0..=1.0).contains(channel))
    );

    for nits in [100.0, 1000.0, 4000.0] {
        let [red, green, blue] = to_rec709_versioned(
            HdrToSdrVersion::V1,
            Hdr::Pq,
            [pq_oetf(nits) as f32, 0.0, 0.0],
        );
        assert!(
            red > green && red > blue,
            "{nits} nits: {red} {green} {blue}"
        );
    }
}

#[test]
fn rec709_bars_in_full_and_limited_range_read_back_to_the_same_scopes() {
    let bars = [
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [1.0, 1.0, 1.0],
        [0.0, 0.0, 0.0],
    ];
    let to_code = |value: f64, range| {
        reference::quantize_signal(value, 8, range).expect("8-bit quantisation is supported")
    };
    let full_rgba: Vec<u8> = bars
        .iter()
        .flat_map(|bar| {
            bar.map(|value| to_code(value, SignalRange::Full))
                .into_iter()
                .chain([255])
        })
        .map(|code| u8::try_from(code).expect("8-bit code"))
        .collect();
    let limited: Vec<[f64; 3]> = bars
        .iter()
        .map(|bar| {
            bar.map(|value| {
                let code = to_code(value, SignalRange::Limited);
                reference::decode_signal(code, 8, SignalRange::Limited)
                    .expect("8-bit decode is supported")
            })
        })
        .collect();
    for (bar, decoded) in bars.iter().zip(&limited) {
        assert_rgb_close(*decoded, *bar, 1e-12);
    }
    let limited_rgba: Vec<u8> = limited
        .iter()
        .flat_map(|rgb| {
            rgb.map(|value| to_code(value, SignalRange::Full))
                .into_iter()
                .chain([255])
        })
        .map(|code| u8::try_from(code).expect("8-bit code"))
        .collect();
    let full = analyze_rgba(bars.len(), 1, &full_rgba).expect("bars match their dimensions");
    let limited = analyze_rgba(bars.len(), 1, &limited_rgba).expect("bars match their dimensions");
    for bin in [54, 182, 18] {
        assert_eq!(full.histogram[bin], 1);
    }
    assert_eq!(full.histogram, limited.histogram);
}
