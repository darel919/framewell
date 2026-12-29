use super::delivery::DeliveryTarget;
use super::range::ExportRange;
use crate::model::{Project, Sequence, Us};
use crate::reference::timeline::selection::{TrackList, track_list};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Problem {
    PresetUnavailable,
    TimelineEmpty,
    RangeInvalid,
    NoAudio,
    TargetUnresolved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Facts {
    pub duration_us: Us,
    pub has_audio: bool,
}

pub fn facts(project: &Project) -> Facts {
    Facts {
        duration_us: project
            .sequence(&project.active_sequence_id)
            .map_or(0, Sequence::duration_us),
        has_audio: !track_list(project, TrackList::AudibleAudio).is_empty()
            || !track_list(project, TrackList::SoundingVideo).is_empty(),
    }
}

pub fn first_problem(
    preset_available: bool,
    timeline: Facts,
    audio_only: bool,
    range: ExportRange,
    target: Option<&DeliveryTarget>,
) -> Option<Problem> {
    if !preset_available {
        Some(Problem::PresetUnavailable)
    } else if timeline.duration_us <= 0 {
        Some(Problem::TimelineEmpty)
    } else if range.duration_us() <= 0 || range.end_us > timeline.duration_us {
        Some(Problem::RangeInvalid)
    } else if audio_only {
        (!timeline.has_audio).then_some(Problem::NoAudio)
    } else {
        target.is_none().then_some(Problem::TargetUnresolved)
    }
}
