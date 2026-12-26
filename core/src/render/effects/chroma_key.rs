use super::declaration::{Effect, control};
use crate::model::Clip;
use crate::render::gles::shaders::Shader;

pub fn effect() -> Effect {
    Effect::new(
        "chromaKey",
        in_use,
        pass,
        vec![
            control("similarity", "Similarity", (0.0, 1.0), 0.01, 0.4),
            control("smoothness", "Smoothness", (0.0, 1.0), 0.01, 0.1),
            control("spill", "Spill", (0.0, 1.0), 0.01, 0.2),
        ],
    )
}

fn in_use(clip: &Clip) -> bool {
    clip.chroma_key.is_some()
}

fn pass(clip: &Clip) -> Option<Shader> {
    in_use(clip).then_some(Shader::Key)
}
