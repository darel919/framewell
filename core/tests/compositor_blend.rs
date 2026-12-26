use framewell_core::compositor::{Domain, Frame, Layer, Output, compose};
use framewell_core::model::{BlendMode, Clip};
use framewell_core::render::grain::GrainAtlas;
use std::sync::OnceLock;

const GREY_BACKDROP: [f32; 4] = [0.5, 0.5, 0.5, 1.0];

fn atlas() -> &'static GrainAtlas {
    static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
    ATLAS.get_or_init(GrainAtlas::generate)
}

fn single_pixel(rgba: [f32; 4]) -> Frame {
    Frame::new(1, 1, vec![rgba]).expect("one pixel frame")
}

fn composite_over(backdrop: [f32; 4], source: [f32; 4], mode: BlendMode) -> [f32; 4] {
    let backdrop_frame = single_pixel(backdrop);
    let source_frame = single_pixel(source);
    let backdrop_clip = Clip::default();
    let source_clip = Clip {
        blend_mode: mode,
        ..Clip::default()
    };
    let layers = [
        Layer {
            source: &backdrop_frame,
            clip: &backdrop_clip,
            lut: None,
            transition: None,
        },
        Layer {
            source: &source_frame,
            clip: &source_clip,
            lut: None,
            transition: None,
        },
    ];
    let output = Output {
        width: 1,
        height: 1,
        time_us: 0,
        domain: Domain::Display,
        graphics_white_nits: framewell_core::model::DEFAULT_GRAPHICS_WHITE_NITS,
    };
    compose(&layers, output, atlas()).pixel(0, 0)
}

fn assert_pixel(actual: [f32; 4], expected: [f32; 4]) {
    for (value, want) in actual.iter().zip(expected) {
        assert!((*value - want).abs() < 1e-5, "{actual:?} != {expected:?}");
    }
}

#[test]
fn each_blend_mode_composites_a_grey_source_over_a_grey_backdrop() {
    let source = [0.25, 0.25, 0.25, 1.0];
    let cases = [
        (BlendMode::Normal, 0.25),
        (BlendMode::Add, 0.75),
        (BlendMode::Multiply, 0.125),
        (BlendMode::Screen, 0.625),
        (BlendMode::Overlay, 0.25),
    ];
    for (mode, grey) in cases {
        let actual = composite_over(GREY_BACKDROP, source, mode);
        assert_pixel(actual, [grey, grey, grey, 1.0]);
    }
}

#[test]
fn overlay_takes_the_screen_branch_above_mid_grey() {
    let actual = composite_over(
        [0.75, 0.75, 0.75, 1.0],
        [0.25, 0.25, 0.25, 1.0],
        BlendMode::Overlay,
    );
    assert_pixel(actual, [0.625, 0.625, 0.625, 1.0]);
}

#[test]
fn partial_source_alpha_mixes_the_blend_with_the_backdrop() {
    let actual = composite_over(GREY_BACKDROP, [0.25, 0.25, 0.25, 0.5], BlendMode::Multiply);
    assert_pixel(actual, [0.3125, 0.3125, 0.3125, 1.0]);
}
