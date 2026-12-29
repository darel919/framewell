use super::declaration::{Effect, animatable};
use super::opacity;
use crate::model::{Clip, Transform};
use crate::render::gles::shaders::Shader;

pub fn effect() -> Effect {
    Effect::new(
        "geometry",
        in_use,
        pass,
        vec![
            animatable("x", "transform_position_x", (-1.0, 1.0), 0.01, 2, 0.0),
            animatable("y", "transform_position_y", (-1.0, 1.0), 0.01, 2, 0.0),
            animatable("scale", "transform_scale", (0.1, 4.0), 0.01, 2, 1.0),
            animatable(
                "rotation",
                "transform_rotation",
                (-180.0, 180.0),
                0.01,
                2,
                0.0,
            ),
            animatable("cropLeft", "crop_left", (0.0, 0.5), 0.01, 2, 0.0),
            animatable("cropTop", "crop_top", (0.0, 0.5), 0.01, 2, 0.0),
            animatable("cropRight", "crop_right", (0.0, 0.5), 0.01, 2, 0.0),
            animatable("cropBottom", "crop_bottom", (0.0, 0.5), 0.01, 2, 0.0),
        ],
    )
}

pub fn field<'a>(transform: &'a mut Transform, id: &str) -> Option<&'a mut f32> {
    Some(match id {
        "x" => &mut transform.x,
        "y" => &mut transform.y,
        "scale" => &mut transform.scale,
        "rotation" => &mut transform.rotation,
        "cropLeft" => &mut transform.crop_left,
        "cropTop" => &mut transform.crop_top,
        "cropRight" => &mut transform.crop_right,
        "cropBottom" => &mut transform.crop_bottom,
        _ => return None,
    })
}

fn in_use(clip: &Clip) -> bool {
    let mut transform = clip.transform.clone();
    transform.opacity = 1.0;
    transform != Transform::default() || animates_geometry(clip)
}

fn animates_geometry(clip: &Clip) -> bool {
    clip.keyframes
        .iter()
        .any(|(key, frames)| key != opacity::ID && !frames.is_empty())
}

fn pass(clip: &Clip) -> Option<Shader> {
    (clip.transform != Transform::default() || !clip.keyframes.is_empty())
        .then_some(Shader::Geometry)
}
