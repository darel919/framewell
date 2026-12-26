use super::declaration::{Effect, control};
use crate::model::Clip;
use crate::render::gles::shaders::Shader;

pub fn effect() -> Effect {
    Effect::new(
        "chromaKey",
        in_use,
        pass,
        vec![
            control("similarity", "chroma_similarity", (0.0, 1.0), 0.01, 2, 0.4),
            control("smoothness", "chroma_smoothness", (0.0, 1.0), 0.01, 2, 0.1),
            control("spill", "chroma_spill", (0.0, 1.0), 0.01, 2, 0.2),
        ],
    )
}

fn in_use(clip: &Clip) -> bool {
    clip.chroma_key.is_some()
}

fn pass(clip: &Clip) -> Option<Shader> {
    in_use(clip).then_some(Shader::Key)
}
