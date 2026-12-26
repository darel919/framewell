use super::declaration::Effect;
use crate::model::Clip;
use crate::render::gles::shaders::Shader;

pub fn effect() -> Effect {
    Effect::new("transition", in_use, pass, Vec::new())
}

fn in_use(clip: &Clip) -> bool {
    clip.transition_in.is_some() || clip.transition_out.is_some()
}

fn pass(clip: &Clip) -> Option<Shader> {
    in_use(clip).then_some(Shader::Transition)
}
