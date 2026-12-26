use super::declaration::{Effect, control};
use crate::model::Clip;
use crate::render::gles::shaders::Shader;

pub fn effect() -> Effect {
    Effect::new(
        "mask",
        in_use,
        pass,
        vec![
            control("centerX", "Centre X", (0.0, 1.0), 0.01, 0.5),
            control("centerY", "Centre Y", (0.0, 1.0), 0.01, 0.5),
            control("width", "Width", (0.01, 1.0), 0.01, 0.5),
            control("height", "Height", (0.01, 1.0), 0.01, 0.5),
            control("rotation", "Rotation (°)", (-180.0, 180.0), 1.0, 0.0),
            control("feather", "Feather", (0.0, 1.0), 0.01, 0.0),
        ],
    )
}

fn in_use(clip: &Clip) -> bool {
    clip.mask.is_some()
}

fn pass(clip: &Clip) -> Option<Shader> {
    in_use(clip).then_some(Shader::Mask)
}
