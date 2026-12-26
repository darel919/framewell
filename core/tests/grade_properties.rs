use framewell_core::model::ColorGrade;
use framewell_core::render::curve_lut;
use framewell_core::render::grade::grade_pixel;

const TOLERANCE: f32 = 2e-3;
const CURVE_TOLERANCE: f32 = 1e-5;
const KNOTS: [[f32; 2]; 4] = [[0.0, 0.0], [0.2, 0.4], [0.6, 0.5], [1.0, 1.0]];

#[test]
fn half_saturation_keeps_the_luma_and_halves_the_chroma_about_it() {
    let grade = ColorGrade {
        saturation: 0.5,
        ..ColorGrade::default()
    };
    let rendered = grade_pixel([0.9, 0.2, 0.4], &grade);
    let expected = [0.66605, 0.31605, 0.41605];
    for (value, want) in rendered.iter().zip(expected) {
        assert!(
            (value - want).abs() < TOLERANCE,
            "{rendered:?} != {expected:?}"
        );
    }
}

#[test]
fn a_multi_knot_curve_passes_through_its_knots_and_never_falls() {
    let table = curve_lut(&KNOTS);
    assert!(table[0].abs() < CURVE_TOLERANCE, "{}", table[0]);
    assert!((table[51] - 0.4).abs() < CURVE_TOLERANCE, "{}", table[51]);
    assert!((table[153] - 0.5).abs() < CURVE_TOLERANCE, "{}", table[153]);
    assert!((table[255] - 1.0).abs() < CURVE_TOLERANCE, "{}", table[255]);
    assert!(table.windows(2).all(|pair| pair[1] >= pair[0]));
    assert!(table.iter().all(|value| (0.0..=1.0).contains(value)));
}
