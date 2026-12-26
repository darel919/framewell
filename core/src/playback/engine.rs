use crate::model::Project;
use crate::playback::dissolve::has_tail;
use crate::reference::timeline::selection::{TrackList, track_list};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Situation {
    pub layered: bool,
    pub decoder_affected: bool,
    pub fallback_active: bool,
    pub failed_layered: bool,
    pub project_changed: bool,
    pub engine_supports: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Step {
    FallbackLayered,
    ReplaceComposition,
    Keep,
}

pub fn step(situation: Situation) -> Step {
    if situation.layered && situation.decoder_affected {
        return if situation.fallback_active {
            Step::Keep
        } else {
            Step::FallbackLayered
        };
    }
    let retry = situation.fallback_active
        && (situation.layered != situation.failed_layered
            || (!situation.layered && situation.project_changed));
    if retry || !situation.engine_supports {
        Step::ReplaceComposition
    } else {
        Step::Keep
    }
}

pub fn needs_layering(project: &Project) -> bool {
    track_list(project, TrackList::PictureTracks).len() > 1 || has_tail(project)
}
