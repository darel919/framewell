use super::shaders::Shader;
use crate::model::Clip;
use crate::render::effects::{Effect, builtin_effects};
use crate::render::plan::colour::{InputStage, input_stage};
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
    passes_for(EFFECTS.get_or_init(builtin_effects), clip)
}

fn passes_for(effects: &[Effect], clip: &Clip) -> Vec<Pass> {
    let mut passes: Vec<_> = effects
        .iter()
        .filter_map(|effect| {
            (effect.pass)(clip).map(|shader| Pass {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_grade_skips_only_the_grade_pass() {
        let neutral = Clip::default();
        assert!(
            !passes(&neutral, true)
                .iter()
                .any(|pass| pass.shader == Shader::Grade)
        );

        let mut graded = Clip::default();
        graded.color.saturation = 0.5;
        assert!(
            passes(&graded, true)
                .iter()
                .any(|pass| pass.shader == Shader::Grade)
        );
    }

    #[test]
    fn a_registered_effect_adds_only_the_pass_it_declares() {
        let effect = Effect::new("testEffect", |_| true, |_| Some(Shader::Fade), Vec::new());
        assert_eq!(
            passes_for(&[effect], &Clip::default()),
            vec![Pass {
                id: "testEffect",
                shader: Shader::Fade,
            }]
        );
    }
}
