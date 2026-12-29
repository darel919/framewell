use super::{SpeedCurve, blend_wanted};
use crate::model::{Clip, ClipKind, Media, MediaKind, Project, Us};
use crate::reference::timeline::selection::{TrackList, track_list};

pub fn is_keyed(clip: &Clip) -> bool {
    !clip.speed_keys.is_empty()
}

pub fn speed_curve(clip: &Clip) -> SpeedCurve {
    SpeedCurve {
        keys: clip.speed_keys.clone(),
        default_speed: clip.speed,
    }
}

pub fn source_span(clip: &Clip, offset_us: Us) -> Us {
    speed_curve(clip).source_span(offset_us)
}

pub fn slipped_source(clip: &Clip, delta_us: Us) -> Us {
    let span = source_span(clip, delta_us);
    if clip.reversed {
        clip.source_in_us.saturating_sub(span)
    } else {
        clip.source_in_us.saturating_add(span)
    }
}

pub fn speed_at(clip: &Clip, offset_us: Us) -> f32 {
    speed_curve(clip).speed_at(offset_us)
}

pub fn blend_for_clip(clip: &Clip) -> bool {
    let curve = speed_curve(clip);
    blend_wanted(clip.smooth_retime, curve.slowest(), curve.is_ramping())
}

pub fn can_reverse(clip: &Clip, media: Option<&Media>) -> bool {
    clip.kind == ClipKind::Media
        && media.is_some_and(|media| matches!(media.kind, MediaKind::Audio | MediaKind::Video))
}

pub fn has_reverse_picture(project: &Project) -> bool {
    let Some(sequence) = project.sequence(&project.active_sequence_id) else {
        return false;
    };
    track_list(project, TrackList::VisibleVideo)
        .into_iter()
        .flat_map(|index| &sequence.tracks[index].clips)
        .any(|clip| clip.reversed)
}
