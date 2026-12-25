use crate::model::{Transition, TransitionKind, Us};
use serde::Deserialize;

const DEFAULT_TRANSITION_US: Us = 500_000;
const MIN_TRANSITION_US: Us = 100_000;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChoiceRequest {
    kind: Option<TransitionKind>,
    current_duration_us: Us,
    clip_duration_us: Us,
}

pub fn chosen(request: ChoiceRequest) -> Option<Transition> {
    let kind = request.kind?;
    let length = if request.current_duration_us > 0 {
        request.current_duration_us
    } else {
        DEFAULT_TRANSITION_US
    };
    Some(Transition {
        kind,
        duration_us: clamp_duration(length, request.clip_duration_us),
        ..Transition::default()
    })
}

fn clamp_duration(duration_us: Us, clip_duration_us: Us) -> Us {
    duration_us.clamp(MIN_TRANSITION_US, clip_duration_us.max(MIN_TRANSITION_US))
}
