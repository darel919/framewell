use crate::model::{AutoCorrection, Clip, ColorGrade};
use crate::render::golden::scenes::case::{Case, Probe, Rgba};
use crate::render::golden::scenes::compose::{layer, render};
use crate::render::golden::scenes::oracle::{opaque, saturate};
use crate::render::golden::scenes::pattern::{self, SIZE};

pub fn cases() -> Vec<Case> {
    vec![
        lift_gamma_gain(),
        auto_then_manual(),
        saturation(),
        hue_rotation(),
        lightness(),
        curve(),
    ]
}

fn graded(name: &'static str, color: ColorGrade, input: Rgba, expected: Rgba) -> Case {
    let source = pattern::solid(input);
    let clip = Clip {
        color,
        ..Clip::default()
    };
    let frame = render(&[layer(&source, &clip)], 0);
    let probes = Probe::grid(SIZE, SIZE, move |_, _| expected);
    Case {
        name,
        frame,
        probes,
    }
}

fn lift_gamma_gain() -> Case {
    let color = ColorGrade {
        lift: [0.0, 0.0, 0.5],
        gamma: [2.0, 1.0, 1.0],
        gain: [1.0, 2.0, 1.0],
        ..ColorGrade::default()
    };
    let input = [0.25, 0.25, 0.0, 1.0];
    graded("grade_lift_gamma_gain", color, input, [0.5, 0.5, 0.5, 1.0])
}

fn auto_then_manual() -> Case {
    let color = ColorGrade {
        gamma: [2.0; 3],
        auto: Some(AutoCorrection {
            gain: [2.0; 3],
            ..AutoCorrection::default()
        }),
        ..ColorGrade::default()
    };
    let input = [0.125, 0.125, 0.125, 1.0];
    graded("grade_auto_then_manual", color, input, [0.5, 0.5, 0.5, 1.0])
}

fn saturation() -> Case {
    let color = ColorGrade {
        saturation: 0.5,
        ..ColorGrade::default()
    };
    let expected = opaque(saturate([0.0, 1.0, 0.0], 0.5));
    graded(
        "grade_saturation_half",
        color,
        [0.0, 1.0, 0.0, 1.0],
        expected,
    )
}

fn hue_rotation() -> Case {
    let color = ColorGrade {
        hue_degrees: 180.0,
        ..ColorGrade::default()
    };
    let expected = [-0.574_800, 0.425_200, 0.425_200, 1.0];
    graded(
        "grade_hue_rotation_180",
        color,
        [1.0, 0.0, 0.0, 1.0],
        expected,
    )
}

fn lightness() -> Case {
    let color = ColorGrade {
        lightness: 0.25,
        ..ColorGrade::default()
    };
    let input = [0.25, 0.25, 0.25, 1.0];
    graded(
        "grade_lightness_quarter",
        color,
        input,
        [0.5, 0.5, 0.5, 1.0],
    )
}

fn curve() -> Case {
    let color = ColorGrade {
        curve: vec![[0.0, 0.0], [0.2, 0.4], [1.0, 1.0]],
        ..ColorGrade::default()
    };
    let input = [0.2, 0.2, 0.2, 1.0];
    graded("grade_curve_knot", color, input, [0.4, 0.4, 0.4, 1.0])
}
