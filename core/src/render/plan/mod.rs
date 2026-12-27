pub mod colour;
pub mod grade;
pub mod grain;
pub mod load;
pub mod mask;

use crate::model::{
    ChromaKey, Clip, ColorGrade, HeldValue, SourceProfile, Transform, Transition, TransitionKind,
    Us, picture_held_fields,
};
use crate::retime::blend_for_clip;
use colour::{InputStage, input_stage};
use grain::GrainPlan;
use mask::MaskPlan;
use serde::{Deserialize, Serialize};

const NO_TRANSITION: f32 = 0.0;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualRequest {
    clip: Box<Clip>,
    output_width: i64,
    output_height: i64,
    adjustment: bool,
    effects: bool,
    #[serde(default)]
    opaque: bool,
    #[serde(default)]
    held: Vec<HeldValue>,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualPlan {
    pub aspect: f32,
    pub chroma_key: Option<ChromaKeyPlan>,
    pub mask: Option<MaskPlan>,
    pub grain: Option<GrainPlan>,
    pub transition: TransitionPlan,
    pub transition_out: TransitionPlan,
    pub grade: bool,
    pub input: InputStage,
    pub retime: bool,
    pub effect_pass: bool,
    pub unavailable: bool,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChromaKeyPlan {
    pub color: [f32; 3],
    pub similarity: f32,
    pub smoothness: f32,
    pub spill: f32,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransitionPlan {
    pub mode: f32,
    pub duration_us: Option<Us>,
    pub ramp_from_us: Us,
    pub ramp_to_us: Us,
}

impl TransitionPlan {
    fn none() -> Self {
        Self {
            mode: NO_TRANSITION,
            duration_us: None,
            ramp_from_us: 0,
            ramp_to_us: 0,
        }
    }

    fn ramp(transition: &Transition, from_us: Us, to_us: Us) -> Self {
        Self {
            mode: kind_mode(transition.kind),
            duration_us: (transition.duration_us > 0).then_some(transition.duration_us),
            ramp_from_us: from_us,
            ramp_to_us: to_us,
        }
    }
}

pub fn visual_plan(request: VisualRequest) -> VisualPlan {
    let clip = &request.clip;
    let clip_layer = request.effects && !request.adjustment;
    let retime = !request.adjustment && blend_for_clip(clip);
    let (transition, transition_out) = transition_plans(clip, clip_layer);
    let unavailable = !picture_held_fields(&request.held, clip).is_empty();
    VisualPlan {
        aspect: request.output_width as f32 / request.output_height.max(1) as f32,
        chroma_key: clip_layer
            .then(|| clip.chroma_key.as_ref().map(chroma_plan))
            .flatten(),
        mask: request
            .effects
            .then(|| clip.mask.as_ref().map(mask::mask_plan))
            .flatten(),
        grain: request
            .effects
            .then(|| grain::grain_plan(clip.film_grain.as_ref(), request.output_height))
            .flatten(),
        transition,
        transition_out,
        grade: request.effects,
        input: input_stage(clip),
        retime,
        effect_pass: effect_pass(&request, retime, unavailable),
        unavailable,
    }
}

fn effect_pass(request: &VisualRequest, retime: bool, unavailable: bool) -> bool {
    request.adjustment
        || !request.opaque
        || retime
        || unavailable
        || (request.effects && has_visible_effect(&request.clip))
}

fn has_visible_effect(clip: &Clip) -> bool {
    clip.transform != Transform::default()
        || clip.color != ColorGrade::default()
        || clip.lut_path.is_some()
        || clip.source_profile == SourceProfile::AppleLog2
        || clip.chroma_key.is_some()
        || clip.mask.is_some()
        || clip.film_grain.is_some()
        || clip.transition_in.is_some()
        || clip.transition_out.is_some()
        || clip.fade_in_us > 0
        || clip.fade_out_us > 0
        || !clip.keyframes.is_empty()
}

fn chroma_plan(key: &ChromaKey) -> ChromaKeyPlan {
    ChromaKeyPlan {
        color: key.color,
        similarity: key.similarity,
        smoothness: key.smoothness,
        spill: key.spill,
    }
}

fn transition_plans(clip: &Clip, clip_layer: bool) -> (TransitionPlan, TransitionPlan) {
    if !clip_layer {
        return (TransitionPlan::none(), TransitionPlan::none());
    }
    let end = clip.duration_us;
    let incoming = clip
        .transition_in
        .as_ref()
        .map_or_else(TransitionPlan::none, |transition| {
            TransitionPlan::ramp(transition, 0, transition.duration_us)
        });
    let outgoing = clip
        .transition_out
        .as_ref()
        .map_or_else(TransitionPlan::none, |transition| {
            TransitionPlan::ramp(transition, end, end - transition.duration_us)
        });
    (incoming, outgoing)
}

pub(crate) fn kind_mode(kind: TransitionKind) -> f32 {
    match kind {
        TransitionKind::FadeFromBlack => 1.0,
        TransitionKind::CrossDissolve => 2.0,
        TransitionKind::Wipe => 3.0,
    }
}

#[cfg(test)]
mod tests;
