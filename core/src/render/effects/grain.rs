use super::declaration::{Effect, control};
use crate::model::Clip;
use crate::render::gles::shaders::Shader;

pub fn effect() -> Effect {
    Effect::new(
        "grain",
        in_use,
        pass,
        vec![
            control("amount", "effects_grain_amount", (0.0, 1.0), 0.01, 2, 0.5),
            control("size", "effects_grain_size", (0.5, 3.0), 0.01, 2, 1.0),
            control("chroma", "effects_grain_color", (0.0, 1.0), 0.01, 2, 0.5),
        ],
    )
}

fn in_use(clip: &Clip) -> bool {
    clip.film_grain.is_some()
}

fn pass(clip: &Clip) -> Option<Shader> {
    in_use(clip).then_some(Shader::Grain)
}
