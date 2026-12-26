use super::shaders::Shader;
use crate::model::{Clip, Transform};
use crate::render::effects::{Effect, Slot, builtin_effects};
use crate::render::plan::colour::{InputStage, input_stage, look_intensity};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pass {
    pub id: &'static str,
    pub shader: Shader,
}

pub fn passes(clip: &Clip, effects: bool) -> Vec<Pass> {
    static EFFECTS: OnceLock<Vec<Effect>> = OnceLock::new();
    if !effects {
        return Vec::new();
    }
    let mut passes: Vec<_> = EFFECTS
        .get_or_init(builtin_effects)
        .iter()
        .filter_map(|effect| {
            shader(clip, effect.slot).map(|shader| Pass {
                id: effect.id,
                shader,
            })
        })
        .collect();
    if input_stage(clip) == InputStage::BuiltIn {
        passes.push(Pass {
            id: "appleLog2",
            shader: Shader::AppleLog2,
        });
    }
    passes.sort_by_key(|pass| pass.shader);
    passes
}

fn shader(clip: &Clip, slot: Slot) -> Option<Shader> {
    match slot {
        Slot::Geometry => (clip.transform != Transform::default() || !clip.keyframes.is_empty())
            .then_some(Shader::Geometry),
        Slot::ChromaKey => clip.chroma_key.as_ref().map(|_| Shader::Key),
        Slot::Grade => Some(Shader::Grade),
        Slot::Curve => (clip.color.curve.len() >= 2).then_some(Shader::Curve),
        Slot::Lut if input_stage(clip) == InputStage::ConversionLut => Some(Shader::Conversion),
        Slot::Lut => (clip.lut_path.is_some()
            && look_intensity(clip.lut_kind, clip.lut_intensity) > 0.0)
            .then_some(Shader::Look),
        Slot::Mask => clip.mask.as_ref().map(|_| Shader::Mask),
        Slot::Grain => clip.film_grain.map(|_| Shader::Grain),
        Slot::Opacity => (clip.transform.opacity != 1.0 || clip.keyframes.contains_key("opacity"))
            .then_some(Shader::Opacity),
        Slot::Fade => (clip.fade_in_us > 0 || clip.fade_out_us > 0).then_some(Shader::Fade),
        Slot::Transition => (clip.transition_in.is_some() || clip.transition_out.is_some())
            .then_some(Shader::Transition),
    }
}
