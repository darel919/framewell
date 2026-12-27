use framewell_core::color::autocorrect::{Outcome, analyze};
use framewell_core::color::hdr::{Hdr, HdrToSdrVersion, pq_eotf, pq_oetf, to_rec709_versioned};
use framewell_core::color::master::{Master, encode_composite};
use framewell_core::color::reference::{self as reference, HdrInput};
use framewell_core::compositor::{Domain, Frame, Layer, Output, compose};
use framewell_core::model::{
    ChromaKey, Clip, ColorGrade, ColourStandard, ColourTags, ColourTransfer,
};
use framewell_core::render::grade::{CreativeGradeVersion, grade_pixel, grade_pixel_versioned};
use framewell_core::render::grain::GrainAtlas;
use framewell_core::render::key::key_pixel;
use std::sync::OnceLock;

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

fn widen(rgb: [f32; 3]) -> [f64; 3] {
    rgb.map(f64::from)
}

#[test]
fn hdr_output_mapping_clamps_negatives_and_grading_keeps_finite_excursions() {
    let bad = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY];
    assert_eq!(
        to_rec709_versioned(HdrToSdrVersion::V1, Hdr::Hlg, bad),
        [0.0; 3]
    );
    assert_eq!(
        to_rec709_versioned(HdrToSdrVersion::V1, Hdr::Pq, bad),
        [0.0; 3]
    );
    assert_eq!(
        reference::hdr_to_sdr_v1(HdrInput::Pq, [f64::NAN, f64::INFINITY, -1.0]),
        [0.0; 3]
    );
    let near_black = to_rec709_versioned(HdrToSdrVersion::V1, Hdr::Pq, [0.0001; 3]);
    assert!(
        near_black
            .iter()
            .all(|channel| channel.is_finite() && *channel > 0.0)
    );
    assert_eq!(
        grade_pixel([f32::NAN, f32::INFINITY, -1.0], &ColorGrade::default()),
        [0.0, 0.0, -1.0]
    );

    let keyed = key_pixel(
        [f32::NAN, f32::INFINITY, 0.5, f32::NAN],
        &ChromaKey::default(),
    );
    assert!(keyed.iter().all(|channel| channel.is_finite()));
    assert_eq!(keyed[3], 0.0);
}

#[test]
fn hdr_to_sdr_v1_maps_diffuse_white_and_keeps_neutrals_monotonic() {
    let diffuse = to_rec709_versioned(HdrToSdrVersion::V1, Hdr::Pq, [pq_oetf(203.0) as f32; 3]);
    assert_close(f64::from(diffuse[0]), 0.949_109_896_397, 1e-5);

    for (hdr, encoding, signal) in [
        (Hdr::Hlg, HdrInput::Hlg, [0.75; 3]),
        (Hdr::Pq, HdrInput::Pq, [pq_oetf(203.0) as f32; 3]),
        (
            Hdr::Pq,
            HdrInput::Pq,
            [reference::pq_oetf(4000.0) as f32, 0.0, 0.0],
        ),
    ] {
        let expected = reference::hdr_to_sdr_v1(encoding, signal.map(f64::from));
        let actual = to_rec709_versioned(HdrToSdrVersion::V1, hdr, signal);
        assert_rgb_close(widen(actual), expected, 2e-5);
    }

    let neutral_levels = [100.0, 203.0, 1000.0, 4000.0].map(|nits| {
        to_rec709_versioned(HdrToSdrVersion::V1, Hdr::Pq, [pq_oetf(nits) as f32; 3])[0]
    });
    assert!(neutral_levels.windows(2).all(|pair| pair[1] > pair[0]));
    assert!(neutral_levels[3] - neutral_levels[2] > 1e-4);
    assert_eq!(
        reference::linear_blend([0.0; 3], [100.0; 3], 0.5),
        [50.0; 3]
    );
}

#[test]
fn mastered_composition_blends_a_100_nit_patch_to_50_nits_in_linear_light() {
    let black = Frame::new(1, 1, vec![[0.0, 0.0, 0.0, 1.0]]).expect("black frame is valid");
    let white_signal = pq_oetf(100.0) as f32;
    let hdr = Frame::new(1, 1, vec![[white_signal, white_signal, white_signal, 1.0]])
        .expect("HDR frame is valid")
        .with_colour(Some(ColourTags {
            standard: ColourStandard::Bt2020,
            transfer: ColourTransfer::Pq,
        }));
    let base = Clip::default();
    let overlay = Clip {
        transform: framewell_core::model::Transform {
            opacity: 0.5,
            ..Default::default()
        },
        ..Clip::default()
    };
    let layers = [
        Layer {
            source: &black,
            clip: &base,
            lut: None,
            transition: None,
        },
        Layer {
            source: &hdr,
            clip: &overlay,
            lut: None,
            transition: None,
        },
    ];
    let output = Output {
        width: 1,
        height: 1,
        time_us: 0,
        domain: Domain::Mastered(Master::Pq),
        graphics_white_nits: framewell_core::model::DEFAULT_GRAPHICS_WHITE_NITS,
    };
    let [red, green, blue, alpha] = compose(&layers, output, grain_atlas()).pixel(0, 0);
    assert_rgb_close(
        [f64::from(red), f64::from(green), f64::from(blue)],
        [50.0 / 1000.0; 3],
        2e-5,
    );
    assert_close(f64::from(alpha), 1.0, 1e-6);

    let code = encode_composite(
        Master::Pq,
        ColourTransfer::Pq,
        [f64::from(red), f64::from(green), f64::from(blue)],
    );
    assert!(
        code.iter()
            .all(|value| (*value - pq_oetf(50.0) as f32).abs() < 1e-5)
    );
}

#[test]
fn saturated_sdr_overlay_over_bright_pq_footage_blends_in_linear_bt2020() {
    let bright_signal = pq_oetf(1_000.0) as f32;
    let footage = Frame::new(
        1,
        1,
        vec![[bright_signal, bright_signal, bright_signal, 1.0]],
    )
    .expect("bright frame is valid")
    .with_colour(Some(ColourTags {
        standard: ColourStandard::Bt2020,
        transfer: ColourTransfer::Pq,
    }));
    let red = Frame::new(1, 1, vec![[1.0, 0.0, 0.0, 1.0]]).expect("opaque red overlay is valid");
    let base = Clip::default();
    let overlay = Clip {
        transform: framewell_core::model::Transform {
            opacity: 0.5,
            ..Default::default()
        },
        ..Clip::default()
    };
    let layers = [
        Layer {
            source: &footage,
            clip: &base,
            lut: None,
            transition: None,
        },
        Layer {
            source: &red,
            clip: &overlay,
            lut: None,
            transition: None,
        },
    ];
    let output = Output {
        width: 1,
        height: 1,
        time_us: 0,
        domain: Domain::Mastered(Master::Pq),
        graphics_white_nits: framewell_core::model::DEFAULT_GRAPHICS_WHITE_NITS,
    };
    let pixel = compose(&layers, output, grain_atlas()).pixel(0, 0);
    let overlay_linear = reference::linear_bt709_to_bt2020([0.203, 0.0, 0.0]);
    let expected = reference::linear_blend([1.0; 3], overlay_linear, 0.5);

    assert_rgb_close(
        [
            f64::from(pixel[0]),
            f64::from(pixel[1]),
            f64::from(pixel[2]),
        ],
        expected,
        2e-5,
    );
    assert!(pixel[0] > pixel[1] && pixel[1] > pixel[2]);
    assert_close(f64::from(pixel[3]), 1.0, 1e-6);
}

#[test]
fn ten_bit_pq_identity_keeps_adjacent_codes_distinct() {
    let mut round_tripped = Vec::with_capacity(1024);
    for code in 0..=1023_u16 {
        let signal = f64::from(code) / 1023.0;
        let output = pq_oetf(pq_eotf(signal));
        let quantized = (output * 1023.0).round() as u16;
        assert_eq!(quantized, code);
        round_tripped.push(output);
    }
    assert_eq!(
        round_tripped
            .windows(2)
            .filter(|pair| pair[1] > pair[0])
            .count(),
        1023
    );
}

#[test]
fn creative_saturation_and_hue_stay_on_their_versioned_rec709_weights() {
    let version = CreativeGradeVersion::Rec709V1;
    let desaturated = ColorGrade {
        saturation: 0.0,
        ..ColorGrade::default()
    };
    assert_rgb_close(
        widen(grade_pixel_versioned(
            [1.0, 0.0, 0.0],
            &desaturated,
            version,
        )),
        [0.2126; 3],
        1e-6,
    );

    let turned = ColorGrade {
        hue_degrees: 137.0,
        ..ColorGrade::default()
    };
    assert_rgb_close(
        widen(grade_pixel_versioned([0.5; 3], &turned, version)),
        [0.5; 3],
        1e-6,
    );
}

#[test]
fn untouched_grade_passes_pixels_through_unchanged() {
    assert_rgb_close(
        widen(grade_pixel([0.25, 0.5, 0.75], &ColorGrade::default())),
        [0.25, 0.5, 0.75],
        1e-6,
    );
}

#[test]
fn auto_color_midtones_use_rec709_signal_luma_and_zero_alpha_stays_safe() {
    let mut pixels = vec![0xff80_8080_u32; 100];
    pixels.extend([0xff59_0000_u32; 2]);
    let outcome = analyze(&[pixels]);
    let Outcome::Corrected { correction, .. } = outcome else {
        panic!("the fixture contains enough signal for a correction")
    };
    assert!((correction.gain[0] - correction.gain[1]).abs() < 1e-7);
    assert!((correction.gain[1] - correction.gain[2]).abs() < 1e-7);

    let keyed = key_pixel([0.0, 1.0, 0.0, 0.0], &ChromaKey::default());
    assert!(keyed.iter().all(|channel| channel.is_finite()));
    assert_eq!(keyed[3], 0.0);
}

fn grain_atlas() -> &'static GrainAtlas {
    static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
    ATLAS.get_or_init(GrainAtlas::generate)
}
