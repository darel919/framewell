pub mod grade;
pub mod grain;
pub mod mask;

use crate::model::{ChromaKey, Clip, Transition, TransitionKind, Us};
use crate::reference::timeline::source::playback_speed;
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
    exporting: bool,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualPlan {
    pub aspect: f32,
    pub chroma_key: Option<ChromaKeyPlan>,
    pub mask: Option<MaskPlan>,
    pub grain: Option<GrainPlan>,
    pub transition: TransitionPlan,
    pub retime: bool,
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
}

pub fn visual_plan(request: VisualRequest) -> VisualPlan {
    let clip = &request.clip;
    let clip_layer = request.effects && !request.adjustment;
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
        transition: if clip_layer {
            transition_plan(clip.transition_in.as_ref())
        } else {
            transition_plan(None)
        },
        retime: request.exporting
            && !request.adjustment
            && clip.smooth_retime
            && playback_speed(clip) < 1.0,
    }
}

fn chroma_plan(key: &ChromaKey) -> ChromaKeyPlan {
    ChromaKeyPlan {
        color: key.color,
        similarity: key.similarity,
        smoothness: key.smoothness,
        spill: key.spill,
    }
}

fn transition_plan(transition: Option<&Transition>) -> TransitionPlan {
    match transition {
        None => TransitionPlan {
            mode: NO_TRANSITION,
            duration_us: None,
        },
        Some(transition) => TransitionPlan {
            mode: kind_mode(transition.kind),
            duration_us: (transition.duration_us > 0).then_some(transition.duration_us),
        },
    }
}

fn kind_mode(kind: TransitionKind) -> f32 {
    match kind {
        TransitionKind::FadeFromBlack => 1.0,
        TransitionKind::CrossDissolve => 2.0,
        TransitionKind::Wipe => 3.0,
    }
}
