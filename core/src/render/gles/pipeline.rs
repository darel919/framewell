use super::shaders::Shader;
use crate::model::Clip;
use crate::render::effects::{Effect, builtin_effects};
use crate::render::fault::stage::{APPLE_LOG2, BLURRED_BACKGROUND, CONVERSION_LUT};
use crate::render::plan::colour::{InputStage, input_stage};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pass {
    pub id: &'static str,
    pub shader: Shader,
}

pub fn passes(clip: &Clip, effects: bool) -> Vec<Pass> {
    if !effects {
        return Vec::new();
    }
    intended_passes(clip)
}

pub fn intended_passes(clip: &Clip) -> Vec<Pass> {
    static EFFECTS: OnceLock<Vec<Effect>> = OnceLock::new();
    passes_for(EFFECTS.get_or_init(builtin_effects), clip)
}

pub fn intended_stages(clip: &Clip) -> Vec<&'static str> {
    let mut stages: Vec<_> = intended_passes(clip).iter().map(|pass| pass.id).collect();
    if clip.blurred_background {
        stages.push(BLURRED_BACKGROUND);
    }
    stages
}

fn passes_for(effects: &[Effect], clip: &Clip) -> Vec<Pass> {
    let mut passes: Vec<_> = effects
        .iter()
        .filter_map(|effect| {
            (effect.pass)(clip).map(|shader| Pass {
                id: logical_id(effect, shader),
                shader,
            })
        })
        .collect();
    if input_stage(clip) == InputStage::BuiltIn {
        passes.push(Pass {
            id: APPLE_LOG2,
            shader: Shader::AppleLog2,
        });
    }
    passes.sort_by_key(|pass| pass.shader);
    passes
}

fn logical_id(effect: &Effect, shader: Shader) -> &'static str {
    match shader {
        Shader::Conversion => CONVERSION_LUT,
        _ => effect.id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{LutKind, SourceProfile};

    fn graded() -> Clip {
        let mut clip = Clip::default();
        clip.color.saturation = 0.5;
        clip
    }

    #[test]
    fn neutral_grade_skips_only_the_grade_pass() {
        let neutral = Clip::default();
        assert!(
            !passes(&neutral, true)
                .iter()
                .any(|pass| pass.shader == Shader::Grade)
        );

        assert!(
            passes(&graded(), true)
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

    #[test]
    fn a_neutral_grade_is_an_intentional_skip() {
        assert!(!intended_stages(&Clip::default()).contains(&"grade"));
    }

    #[test]
    fn an_active_grade_stays_intended_when_effects_are_disabled() {
        let clip = graded();
        assert!(intended_stages(&clip).contains(&"grade"));
        assert!(passes(&clip, false).is_empty());
    }

    #[test]
    fn conversion_lut_and_apple_log_are_named_obligations() {
        let conversion = Clip {
            lut_path: Some("camera.cube".into()),
            lut_kind: LutKind::Conversion,
            ..Clip::default()
        };
        let stages = intended_stages(&conversion);
        assert!(stages.contains(&CONVERSION_LUT));
        assert!(!stages.contains(&"lut"));

        let log = Clip {
            source_profile: SourceProfile::AppleLog2,
            ..Clip::default()
        };
        assert!(intended_stages(&log).contains(&APPLE_LOG2));
    }
}
