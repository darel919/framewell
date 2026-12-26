use crate::model::{Clip, Transform, Us};
use crate::render::keyframe_value;

pub fn sampled_transform(clip: &Clip, clip_time_us: Us) -> Transform {
    let base = &clip.transform;
    let at = |key: &str, default: f32| match clip.keyframes.get(key) {
        Some(keys) => keyframe_value(keys, clip_time_us, default),
        None => default,
    };
    Transform {
        x: at("x", base.x),
        y: at("y", base.y),
        scale: at("scale", base.scale),
        rotation: at("rotation", base.rotation) % 360.0,
        crop_left: at("cropLeft", base.crop_left),
        crop_top: at("cropTop", base.crop_top),
        crop_right: at("cropRight", base.crop_right),
        crop_bottom: at("cropBottom", base.crop_bottom),
        opacity: at("opacity", base.opacity),
    }
}
