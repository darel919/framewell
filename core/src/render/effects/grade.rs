use super::declaration::{Effect, control};
use crate::model::{Clip, ColorGrade};
use crate::render::gles::shaders::Shader;

pub fn effect() -> Effect {
    Effect::new(
        "grade",
        in_use,
        pass,
        vec![
            control("saturation", "grade_saturation", (0.0, 2.0), 0.01, 2, 1.0),
            control("hueDegrees", "grade_hue", (-180.0, 180.0), 1.0, 0, 0.0),
            control("lightness", "grade_lightness", (-0.5, 0.5), 0.01, 2, 0.0),
        ],
    )
}

fn in_use(clip: &Clip) -> bool {
    let mut grade = clip.color.clone();
    grade.curve.clear();
    grade != ColorGrade::default()
}

fn pass(clip: &Clip) -> Option<Shader> {
    (!neutral(&clip.color)).then_some(Shader::Grade)
}

fn neutral(grade: &ColorGrade) -> bool {
    grade.auto.is_none()
        && grade.lift == [0.0; 3]
        && grade.gamma == [1.0; 3]
        && grade.gain == [1.0; 3]
        && grade.saturation == 1.0
        && grade.hue_degrees == 0.0
        && grade.lightness == 0.0
        && grade.curve.len() < 2
}
