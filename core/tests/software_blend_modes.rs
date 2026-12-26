use framewell_core::compositor::{Domain, Frame, Layer, Output, compose};
use framewell_core::model::{BlendMode, Clip};
use framewell_core::render::grain::GrainAtlas;
use std::sync::OnceLock;

const TOLERANCE: f32 = 1e-3;
const DIFFERENCE: f32 = 1e-3;
const BACKDROP: [f32; 3] = [0.2, 0.5, 0.8];
const SOURCE: [f32; 3] = [0.6, 0.4, 0.3];

fn atlas() -> &'static GrainAtlas {
    static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
    ATLAS.get_or_init(GrainAtlas::generate)
}

fn opaque(rgb: [f32; 3]) -> Frame {
    Frame::new(1, 1, vec![[rgb[0], rgb[1], rgb[2], 1.0]]).expect("one pixel frame")
}

fn composite(mode: BlendMode) -> [f32; 4] {
    let backdrop = opaque(BACKDROP);
    let source = opaque(SOURCE);
    let backdrop_clip = Clip::default();
    let source_clip = Clip {
        blend_mode: mode,
        ..Clip::default()
    };
    let layers = [
        Layer {
            source: &backdrop,
            clip: &backdrop_clip,
            lut: None,
            transition: None,
        },
        Layer {
            source: &source,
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

fn assert_rgb_opaque(actual: [f32; 4], expected: [f32; 3]) {
    for (value, want) in actual.iter().take(3).zip(expected) {
        assert!(
            (value - want).abs() < TOLERANCE,
            "{actual:?} != {expected:?}"
        );
    }
    assert!(
        (actual[3] - 1.0).abs() < TOLERANCE,
        "{actual:?} is not opaque"
    );
}

fn differs_from_normal(actual: [f32; 4], normal: [f32; 4]) -> bool {
    actual
        .iter()
        .zip(normal)
        .any(|(value, reference)| (value - reference).abs() > DIFFERENCE)
}

#[test]
fn each_blend_mode_composites_to_its_formula_and_differs_from_normal() {
    let cases = [
        (BlendMode::Normal, [0.6, 0.4, 0.3]),
        (BlendMode::Add, [0.8, 0.9, 1.0]),
        (BlendMode::Multiply, [0.12, 0.2, 0.24]),
        (BlendMode::Screen, [0.68, 0.7, 0.86]),
        (BlendMode::Overlay, [0.24, 0.4, 0.72]),
    ];
    let normal = composite(BlendMode::Normal);
    for (mode, expected) in cases {
        let actual = composite(mode);
        assert_rgb_opaque(actual, expected);
        if mode != BlendMode::Normal {
            assert!(
                differs_from_normal(actual, normal),
                "{mode:?} composites like Normal: {actual:?}"
            );
        }
    }
}
