use framewell_core::compositor::{Domain, Frame, Layer, Output, compose};
use framewell_core::model::{Clip, LutKind, SourceProfile};
use framewell_core::render::grain::GrainAtlas;
use framewell_core::render::{Lut3d, LutDomain};
use std::sync::OnceLock;

const TOLERANCE: f32 = 2e-3;
const SIZE: usize = 4;

fn atlas() -> &'static GrainAtlas {
    static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
    ATLAS.get_or_init(GrainAtlas::generate)
}

fn inverted_red_halved_blue() -> Lut3d {
    let mut rgb = Vec::with_capacity(2 * 2 * 2 * 3);
    for blue in 0..2 {
        for green in 0..2 {
            for red in 0..2 {
                rgb.extend([1.0 - red as f32, green as f32, 0.5 * blue as f32]);
            }
        }
    }
    Lut3d {
        size: 2,
        rgb,
        domain: LutDomain::UNIT,
    }
}

fn through_lut(clip: &Clip, lut: &Lut3d, source: &Frame) -> Frame {
    let layers = [Layer {
        source,
        clip,
        lut: Some(lut),
        transition: None,
    }];
    let output = Output {
        width: SIZE,
        height: SIZE,
        time_us: 0,
        domain: Domain::Display,
        graphics_white_nits: framewell_core::model::DEFAULT_GRAPHICS_WHITE_NITS,
    };
    compose(&layers, output, atlas())
}

fn assert_pixel(actual: [f32; 4], expected: [f32; 4], label: &str) {
    for (value, want) in actual.iter().zip(expected) {
        assert!(
            (value - want).abs() < TOLERANCE,
            "{label}: {actual:?} != {expected:?}"
        );
    }
}

#[test]
fn a_conversion_lut_replaces_the_log_curve_and_is_applied_once_across_a_ramp() {
    let lut = inverted_red_halved_blue();
    let clip = Clip {
        lut_path: Some("log.cube".into()),
        lut_kind: LutKind::Conversion,
        source_profile: SourceProfile::AppleLog2,
        lut_intensity: 0.5,
        ..Clip::default()
    };
    let ramp = Frame::from_fn(SIZE, SIZE, |x, _| [x as f32 / 3.0, 0.5, 0.75, 1.0]);
    let rendered = through_lut(&clip, &lut, &ramp);
    for x in 0..SIZE {
        let red = x as f32 / 3.0;
        assert_pixel(
            rendered.pixel(x, 0),
            [1.0 - red, 0.5, 0.375, 1.0],
            &format!("conversion column {x}"),
        );
    }
}

#[test]
fn a_look_lut_at_half_strength_mixes_linearly_with_the_graded_image() {
    let lut = inverted_red_halved_blue();
    let clip = Clip {
        lut_intensity: 0.5,
        ..Clip::default()
    };
    let source = Frame::from_fn(SIZE, SIZE, |_, _| [0.25, 0.5, 0.75, 1.0]);
    let rendered = through_lut(&clip, &lut, &source);
    assert_pixel(rendered.pixel(1, 1), [0.5, 0.5, 0.5625, 1.0], "look at 50%");
}

#[test]
fn a_look_lut_at_full_and_zero_strength_replaces_or_leaves_the_graded_image() {
    let lut = inverted_red_halved_blue();
    let source = Frame::from_fn(SIZE, SIZE, |_, _| [0.25, 0.5, 0.75, 1.0]);
    let full = through_lut(
        &Clip {
            lut_intensity: 1.0,
            ..Clip::default()
        },
        &lut,
        &source,
    );
    assert_pixel(full.pixel(1, 1), [0.75, 0.5, 0.375, 1.0], "look at 100%");
    let none = through_lut(
        &Clip {
            lut_intensity: 0.0,
            ..Clip::default()
        },
        &lut,
        &source,
    );
    assert_pixel(none.pixel(1, 1), [0.25, 0.5, 0.75, 1.0], "look at 0%");
}
