use framewell_core::model::{AutoCorrection, ColorGrade};
use framewell_core::render::grade::grade_pixel;

const GREY: [f32; 3] = [0.5; 3];
const TOLERANCE: f32 = 2e-3;

fn assert_rgb(actual: [f32; 3], expected: [f32; 3]) {
    for (got, want) in actual.iter().zip(expected) {
        assert!((got - want).abs() < TOLERANCE, "{actual:?} != {expected:?}");
    }
}

fn with(edit: impl FnOnce(&mut ColorGrade)) -> ColorGrade {
    let mut grade = ColorGrade::default();
    edit(&mut grade);
    grade
}

#[test]
fn each_grade_control_matches_its_reference_on_known_pixels() {
    assert_rgb(grade_pixel(GREY, &ColorGrade::default()), GREY);
    assert_rgb(grade_pixel(GREY, &with(|g| g.lift = [0.1; 3])), [0.55; 3]);
    assert_rgb(grade_pixel(GREY, &with(|g| g.gain = [0.8; 3])), [0.4; 3]);
    assert_rgb(
        grade_pixel(GREY, &with(|g| g.gamma = [2.0; 3])),
        [0.5_f32.sqrt(); 3],
    );
    assert_rgb(
        grade_pixel(
            GREY,
            &with(|g| {
                g.auto = Some(AutoCorrection {
                    gain: [0.8; 3],
                    ..AutoCorrection::default()
                })
            }),
        ),
        [0.4; 3],
    );
    assert_rgb(
        grade_pixel([1.0, 0.0, 0.0], &with(|g| g.saturation = 0.0)),
        [0.2126; 3],
    );
    assert_rgb(
        grade_pixel([1.0, 0.0, 0.0], &with(|g| g.hue_degrees = 180.0)),
        [-0.5748, 0.4252, 0.4252],
    );
    assert_rgb(grade_pixel(GREY, &with(|g| g.lightness = 0.1)), [0.6; 3]);
    assert_rgb(
        grade_pixel(GREY, &with(|g| g.curve = vec![[0.0, 0.0], [1.0, 0.5]])),
        [0.5 * 128.0 / 255.0; 3],
    );
}

#[test]
fn zero_gamma_is_floored_and_never_produces_non_finite_channels() {
    let graded = grade_pixel(GREY, &with(|g| g.gamma = [0.0; 3]));
    assert!(graded.iter().all(|channel| channel.is_finite()));
    assert_rgb(graded, [0.0; 3]);
}

#[test]
fn gain_and_an_identity_curve_preserve_signed_headroom() {
    let grade = with(|g| {
        g.gain = [2.0; 3];
        g.curve = vec![[0.0, 0.0], [1.0, 1.0]];
    });
    let actual = grade_pixel([-0.125, 0.5, 1.25], &grade);
    for (got, expected) in actual.into_iter().zip([-0.25, 1.0, 2.5]) {
        assert!((got - expected).abs() < 1e-6, "{actual:?}");
    }
}
