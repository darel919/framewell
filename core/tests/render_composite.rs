use framewell_core::model::BlendMode;
use framewell_core::render::blend::{Rgba, TRANSPARENT, composite};
use framewell_core::render::composite::{CompositeError, Layer, composite_stack, opaque_layer};

const RED: Rgba = [1.0, 0.0, 0.0, 1.0];
const BLUE_HALF: Rgba = [0.0, 0.0, 1.0, 0.5];
const GREY: Rgba = [0.5, 0.5, 0.5, 1.0];

fn layer(pixels: &[Rgba], opacity: f32, blend: BlendMode) -> Layer<'_> {
    Layer {
        pixels,
        opacity,
        blend,
    }
}

#[test]
fn empty_stack_is_transparent_black() {
    let out = composite_stack(2, 1, &[]).unwrap();
    assert_eq!(out, vec![TRANSPARENT; 2]);
}

#[test]
fn single_opaque_layer_is_returned_unchanged() {
    let pixels = [RED, GREY];
    let out = composite_stack(2, 1, &[opaque_layer(&pixels)]).unwrap();
    assert_eq!(out, pixels.to_vec());
}

#[test]
fn normal_stack_matches_pairwise_over() {
    let bottom = [RED];
    let top = [BLUE_HALF];
    let out = composite_stack(1, 1, &[opaque_layer(&bottom), opaque_layer(&top)]).unwrap();
    let expected = composite(BlendMode::Normal, RED, BLUE_HALF);
    assert_eq!(out, vec![expected]);
}

#[test]
fn layer_order_changes_the_result_for_blend_modes() {
    let a = [[0.8, 0.2, 0.4, 1.0]];
    let b = [[0.3, 0.9, 0.6, 1.0]];
    let ab = composite_stack(
        1,
        1,
        &[opaque_layer(&a), layer(&b, 1.0, BlendMode::Multiply)],
    )
    .unwrap();
    let ba = composite_stack(
        1,
        1,
        &[opaque_layer(&b), layer(&a, 1.0, BlendMode::Multiply)],
    )
    .unwrap();
    // Multiply is commutative for opaque pixels, so the order must not matter here.
    assert_eq!(ab, ba);
    // A half-transparent white layer in Screen mode changes the result depending on
    // whether a later opaque layer sits above it.
    let over_half = [[1.0, 1.0, 1.0, 0.5]];
    let first = composite_stack(
        1,
        1,
        &[
            opaque_layer(&a),
            layer(&over_half, 1.0, BlendMode::Screen),
            opaque_layer(&b),
        ],
    )
    .unwrap();
    let second = composite_stack(
        1,
        1,
        &[
            opaque_layer(&a),
            opaque_layer(&b),
            layer(&over_half, 1.0, BlendMode::Screen),
        ],
    )
    .unwrap();
    assert_ne!(first, second);
}

#[test]
fn layer_opacity_scales_its_alpha() {
    let bottom = [RED];
    let top = [BLUE_HALF];
    let full = composite_stack(
        1,
        1,
        &[opaque_layer(&bottom), layer(&top, 1.0, BlendMode::Normal)],
    )
    .unwrap();
    let none = composite_stack(
        1,
        1,
        &[opaque_layer(&bottom), layer(&top, 0.0, BlendMode::Normal)],
    )
    .unwrap();
    assert_eq!(none, vec![RED]);
    let half = composite_stack(
        1,
        1,
        &[opaque_layer(&bottom), layer(&top, 0.5, BlendMode::Normal)],
    )
    .unwrap();
    assert_ne!(half, full);
    assert_eq!(half[0][3], 1.0);
}

#[test]
fn out_of_range_opacity_is_clamped() {
    let pixels = [RED];
    let above = composite_stack(1, 1, &[layer(&pixels, 4.0, BlendMode::Normal)]).unwrap();
    let below = composite_stack(1, 1, &[layer(&pixels, -2.0, BlendMode::Normal)]).unwrap();
    assert_eq!(above, vec![RED]);
    assert_eq!(below, vec![TRANSPARENT]);
}

#[test]
fn size_mismatch_names_the_layer() {
    let good = [RED, GREY];
    let short = [RED];
    let error = composite_stack(2, 1, &[opaque_layer(&good), opaque_layer(&short)]).unwrap_err();
    assert_eq!(
        error,
        CompositeError::SizeMismatch {
            layer: 1,
            expected: 2,
            actual: 1
        }
    );
    assert!(error.to_string().contains("layer 1"));
}
