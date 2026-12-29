use crate::model::{Clip, Project};
use crate::playback::{effect_health, effect_spans, engine, held_spans, overlay};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    UnavailableEffects {
        clip: Box<Clip>,
        fallback_active: bool,
        adjustment_layers_above: Vec<Clip>,
    },
    RecordFault {
        clip: Box<Clip>,
        stage: String,
        message: Option<String>,
        kind: String,
    },
    FaultedStages {
        clip: Box<Clip>,
    },
    UnavailableSpans {
        project: Box<Project>,
        fallback_active: bool,
    },
    HeldSpans {
        project: Box<Project>,
    },
    OverlayTrack {
        project: Box<Project>,
        clip: Box<Clip>,
        selected_track_id: Option<String>,
    },
    NeedsLayering {
        project: Box<Project>,
    },
    EngineStep {
        situation: engine::Situation,
    },
}

pub fn call(request: Request) -> Result<Value, String> {
    Ok(match request {
        Request::UnavailableEffects {
            clip,
            fallback_active,
            adjustment_layers_above,
        } => json!(effect_health::unavailable_effects(
            &clip,
            fallback_active,
            &adjustment_layers_above,
        )),
        Request::RecordFault {
            clip,
            stage,
            message,
            kind,
        } => json!(effect_health::record_fault(
            &clip,
            &stage,
            message.as_deref(),
            &kind,
        )),
        Request::FaultedStages { clip } => json!(effect_health::faulted_stages(&clip)),
        Request::UnavailableSpans {
            project,
            fallback_active,
        } => json!(effect_spans::unavailable_spans(&project, fallback_active)?),
        Request::HeldSpans { project } => json!(held_spans::held_spans(&project)),
        Request::OverlayTrack {
            project,
            clip,
            selected_track_id,
        } => json!(overlay::overlay_track(
            &project,
            &clip,
            selected_track_id.as_deref(),
        )),
        Request::NeedsLayering { project } => json!(engine::needs_layering(&project)),
        Request::EngineStep { situation } => json!(engine::step(situation)),
    })
}
