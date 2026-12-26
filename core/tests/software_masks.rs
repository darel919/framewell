use framewell_core::compositor::{Domain, Frame, Layer, Output, compose};
use framewell_core::model::{Clip, ColorGrade, GradeMask, MaskShape};
use framewell_core::render::grain::GrainAtlas;
use std::sync::OnceLock;

const TOLERANCE: f32 = 1e-4;
const SIZE: usize = 8;
const SOURCE: [f32; 4] = [0.8, 0.2, 0.4, 1.0];
const LUMA: f32 = 0.4022;

fn atlas() -> &'static GrainAtlas {
    static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
    ATLAS.get_or_init(GrainAtlas::generate)
}

fn masked(mask: GradeMask) -> Frame {
    let source = Frame::from_fn(SIZE, SIZE, |_, _| SOURCE);
    let clip = Clip {
        color: ColorGrade {
            saturation: 0.0,
            ..ColorGrade::default()
        },
        mask: Some(mask),
        ..Clip::default()
    };
    let layers = [Layer {
        source: &source,
        clip: &clip,
        lut: None,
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

fn luma_grey() -> [f32; 4] {
    [LUMA, LUMA, LUMA, 1.0]
}

#[test]
fn an_ellipse_leaves_diagonal_pixels_outside_that_a_rectangle_covers() {
    let size = 0.4;
    let ellipse = masked(GradeMask {
        shape: MaskShape::Ellipse,
        width: size,
        height: size,
        ..GradeMask::default()
    });
    let rectangle = masked(GradeMask {
        width: size,
        height: size,
        ..GradeMask::default()
    });
    assert_pixel(ellipse.pixel(2, 2), SOURCE, "ellipse diagonal");
    assert_pixel(rectangle.pixel(2, 2), luma_grey(), "rectangle diagonal");
    assert_pixel(ellipse.pixel(2, 3), luma_grey(), "ellipse axis");
    assert_pixel(rectangle.pixel(2, 3), luma_grey(), "rectangle axis");
}

#[test]
fn feather_gives_half_coverage_on_the_nominal_edge() {
    let feathered = masked(GradeMask {
        width: 0.375,
        height: 0.5,
        feather: 0.4,
        ..GradeMask::default()
    });
    let half = [
        0.5 * SOURCE[0] + 0.5 * LUMA,
        0.5 * SOURCE[1] + 0.5 * LUMA,
        0.5 * SOURCE[2] + 0.5 * LUMA,
        1.0,
    ];
    assert_pixel(feathered.pixel(2, 3), half, "feather edge");
    assert_pixel(feathered.pixel(0, 3), SOURCE, "outside feather");
}

#[test]
fn rotation_turns_the_rectangle_with_the_mask() {
    let upright_mask = GradeMask {
        width: 0.75,
        height: 0.25,
        ..GradeMask::default()
    };
    let turned_mask = GradeMask {
        rotation: 90.0,
        ..upright_mask
    };
    let upright = masked(upright_mask);
    let turned = masked(turned_mask);
    assert_pixel(upright.pixel(1, 3), luma_grey(), "upright wide");
    assert_pixel(turned.pixel(1, 3), SOURCE, "turned wide");
    assert_pixel(upright.pixel(3, 1), SOURCE, "upright tall");
    assert_pixel(turned.pixel(3, 1), luma_grey(), "turned tall");
}
