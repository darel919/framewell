use super::declaration::{Effect, control};
use crate::model::Clip;
use crate::render::gles::shaders::Shader;

pub fn effect() -> Effect {
    Effect::new(
        "mask",
        in_use,
        pass,
        vec![
            control("centerX", "mask_center_x", (0.0, 1.0), 0.01, 2, 0.5),
            control("centerY", "mask_center_y", (0.0, 1.0), 0.01, 2, 0.5),
            control("width", "mask_width", (0.01, 1.0), 0.01, 2, 0.5),
            control("height", "mask_height", (0.01, 1.0), 0.01, 2, 0.5),
            control("rotation", "mask_rotation", (-180.0, 180.0), 1.0, 0, 0.0),
            control("feather", "mask_feather", (0.0, 1.0), 0.01, 2, 0.0),
        ],
    )
}

fn in_use(clip: &Clip) -> bool {
    clip.mask.is_some()
}

fn pass(clip: &Clip) -> Option<Shader> {
    in_use(clip).then_some(Shader::Mask)
}
