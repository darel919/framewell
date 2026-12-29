use framewell_core::model::{ChromaKey, ColorGrade};
use framewell_core::render::grade::grade_pixel;
use framewell_core::render::key::key_pixel;

const TOLERANCE: f32 = 1e-4;

fn assert_rgb(actual: [f32; 3], expected: [f32; 3]) {
    for (got, want) in actual.iter().zip(expected) {
        assert!((got - want).abs() < TOLERANCE, "{actual:?} != {expected:?}");
    }
}

fn green_key(similarity: f32) -> ChromaKey {
    ChromaKey {
        color: [0.0, 1.0, 0.0],
        similarity,
        smoothness: 0.1,
        spill: 0.2,
    }
}

#[test]
fn spill_pulls_only_the_dominant_key_channel_toward_the_other_two() {
    let keyed = key_pixel([0.2, 0.9, 0.2, 1.0], &green_key(0.0));
    assert_rgb([keyed[0], keyed[1], keyed[2]], [0.2, 0.76, 0.2]);
    assert!((keyed[3] - 1.0).abs() < TOLERANCE);
}

#[test]
fn a_partly_keyed_green_has_alpha_from_its_bt709_chroma_distance() {
    let key_chroma_ring = (0.385_428_f32.powi(2) + 0.454_153_f32.powi(2)).sqrt();
    let green_fraction = 1.0 - 0.45 / key_chroma_ring;
    let keyed = key_pixel([0.0, green_fraction, 0.0, 1.0], &green_key(0.4));
    assert!((keyed[3] - 0.5).abs() < 1e-3, "alpha {}", keyed[3]);
    assert!((keyed[1] - 0.8 * green_fraction).abs() < TOLERANCE);
}

#[test]
fn non_finite_key_inputs_are_zeroed_before_keying() {
    let keyed = key_pixel([f32::NAN, 1.0, 0.0, 1.0], &green_key(0.4));
    assert_eq!(keyed[0], 0.0);
    assert!(keyed.iter().all(|value| value.is_finite()));
}

#[test]
fn saturation_scales_chroma_about_the_rec709_luma() {
    let grade = ColorGrade {
        saturation: 0.5,
        ..ColorGrade::default()
    };
    assert_rgb(
        grade_pixel([0.8, 0.4, 0.2], &grade),
        [0.6353, 0.4353, 0.3353],
    );
}

#[test]
fn a_half_turn_of_hue_reflects_chroma_about_the_luma() {
    let grade = ColorGrade {
        hue_degrees: 180.0,
        ..ColorGrade::default()
    };
    assert_rgb(
        grade_pixel([0.8, 0.4, 0.2], &grade),
        [0.1412, 0.5412, 0.7412],
    );
}

#[test]
fn lift_is_applied_before_gain() {
    let grade = ColorGrade {
        lift: [0.1; 3],
        gain: [0.8; 3],
        ..ColorGrade::default()
    };
    assert_rgb(grade_pixel([0.5; 3], &grade), [0.44; 3]);
}
