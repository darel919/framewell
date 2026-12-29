use super::declaration::Effect;
use crate::model::Clip;
use crate::render::gles::shaders::Shader;

pub fn effect() -> Effect {
    Effect::new("curve", in_use, pass, Vec::new())
}

fn in_use(clip: &Clip) -> bool {
    !clip.color.curve.is_empty()
}

fn pass(clip: &Clip) -> Option<Shader> {
    (clip.color.curve.len() >= 2).then_some(Shader::Curve)
}
