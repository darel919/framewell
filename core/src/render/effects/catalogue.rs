use super::declaration::Effect;
use super::{chroma_key, curve, fade, geometry, grade, grain, lut, mask, opacity, transition};

pub fn builtin_effects() -> Vec<Effect> {
    vec![
        grade::effect(),
        curve::effect(),
        lut::effect(),
        chroma_key::effect(),
        mask::effect(),
        grain::effect(),
        geometry::effect(),
        opacity::effect(),
        fade::effect(),
        transition::effect(),
    ]
}
