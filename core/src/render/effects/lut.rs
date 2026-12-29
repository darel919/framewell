use super::declaration::{Effect, control};
use crate::model::Clip;
use crate::render::gles::shaders::Shader;
use crate::render::plan::colour::{InputStage, input_stage, look_intensity};

pub fn effect() -> Effect {
    Effect::new(
        "lut",
        in_use,
        pass,
        vec![control(
            "lutIntensity",
            "lut_intensity",
            (0.0, 1.0),
            0.01,
            2,
            1.0,
        )],
    )
}

fn in_use(clip: &Clip) -> bool {
    clip.lut_path.is_some()
}

fn pass(clip: &Clip) -> Option<Shader> {
    if input_stage(clip) == InputStage::ConversionLut {
        Some(Shader::Conversion)
    } else {
        (clip.lut_path.is_some() && look_intensity(clip.lut_kind, clip.lut_intensity) > 0.0)
            .then_some(Shader::Look)
    }
}
