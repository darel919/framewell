use super::declaration::Effect;
use crate::model::Clip;
use crate::render::gles::shaders::Shader;

pub fn effect() -> Effect {
    Effect::new("fade", in_use, pass, Vec::new())
}

fn in_use(clip: &Clip) -> bool {
    clip.fade_in_us > 0 || clip.fade_out_us > 0
}

fn pass(clip: &Clip) -> Option<Shader> {
    in_use(clip).then_some(Shader::Fade)
}
