use super::declaration::{Effect, animatable};
use crate::model::Clip;
use crate::render::gles::shaders::Shader;

pub const ID: &str = "opacity";

pub fn effect() -> Effect {
    Effect::new(
        ID,
        in_use,
        pass,
        vec![animatable(ID, "Opacity", (0.0, 1.0), 0.01, 1.0)],
    )
}

fn in_use(clip: &Clip) -> bool {
    clip.transform.opacity != 1.0 || animates(clip)
}

fn animates(clip: &Clip) -> bool {
    clip.keyframes
        .get(ID)
        .is_some_and(|frames| !frames.is_empty())
}

fn pass(clip: &Clip) -> Option<Shader> {
    (clip.transform.opacity != 1.0 || clip.keyframes.contains_key(ID)).then_some(Shader::Opacity)
}
