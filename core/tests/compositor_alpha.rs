use framewell_core::compositor::{
    ActiveTransition, Domain, Frame, Layer, Output, compose, compose_onto, estimate, interpolate,
};
use framewell_core::model::{Clip, ColorGrade, DEFAULT_GRAPHICS_WHITE_NITS, TransitionKind};
use framewell_core::render::grain::GrainAtlas;
use std::sync::OnceLock;

fn atlas() -> &'static GrainAtlas {
    static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
    ATLAS.get_or_init(GrainAtlas::generate)
}

fn display(width: usize, height: usize) -> Output {
    Output {
        width,
        height,
        time_us: 0,
        domain: Domain::Display,
        graphics_white_nits: DEFAULT_GRAPHICS_WHITE_NITS,
    }
}

fn one_pixel(pixel: [f32; 4]) -> Frame {
    Frame::new(1, 1, vec![pixel]).expect("one pixel frame")
}

fn layer<'a>(source: &'a Frame, clip: &'a Clip) -> Layer<'a> {
    Layer {
        source,
        clip,
        lut: None,
        transition: None,
    }
}

fn assert_close(actual: [f32; 4], expected: [f32; 4]) {
    for (value, want) in actual.iter().zip(expected) {
        assert!((value - want).abs() < 1e-5, "{actual:?} != {expected:?}");
    }
}

#[test]
fn a_grade_on_translucent_text_acts_on_its_straight_colour_before_it_composites() {
    let white = one_pixel([1.0; 4]);
    let text = one_pixel([0.5, 0.5, 0.5, 0.5]);
    let graded = Clip {
        color: ColorGrade {
            gain: [0.5; 3],
            ..ColorGrade::default()
        },
        ..Clip::default()
    };
    let backdrop = compose(&[layer(&white, &Clip::default())], display(1, 1), atlas());
    let frame = compose_onto(&backdrop, &[layer(&text, &graded)], display(1, 1), atlas());
    assert_close(frame.pixel(0, 0), [0.625, 0.625, 0.625, 1.0]);
}

#[test]
fn a_cross_dissolve_scales_only_the_alpha_of_straight_text() {
    let white = one_pixel([1.0; 4]);
    let text = one_pixel([0.2, 0.2, 0.2, 1.0]);
    let plain = Clip::default();
    let dissolving = Layer {
        transition: Some(ActiveTransition {
            kind: TransitionKind::CrossDissolve,
            progress: 0.5,
        }),
        ..layer(&text, &plain)
    };
    let backdrop = compose(&[layer(&white, &Clip::default())], display(1, 1), atlas());
    let frame = compose_onto(&backdrop, &[dissolving], display(1, 1), atlas());
    assert_close(frame.pixel(0, 0), [0.6, 0.6, 0.6, 1.0]);
}

#[test]
fn a_blend_between_opaque_white_and_transparent_black_keeps_the_edge_white() {
    let white = Frame::from_fn(16, 16, |_, _| [1.0; 4]);
    let clear = Frame::from_fn(16, 16, |_, _| [0.0; 4]);
    let field = estimate(&white, &clear).expect("same size frames");
    let blended = interpolate(&field, &white, &clear, 0.5).expect("same size frames");
    for y in 0..16 {
        for x in 0..16 {
            assert_close(blended.pixel(x, y), [1.0, 1.0, 1.0, 0.5]);
        }
    }
}
