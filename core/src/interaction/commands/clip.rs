use super::ripple;
use crate::edit::{ClipMove, Edge, TimelineEdit, TrimMode};
use crate::interaction::view;
use crate::model::{Clip, Project, Track, Us};

pub fn move_clips(
    project: &Project,
    clip_ids: &[String],
    primary_id: &str,
    delta_us: Us,
    target_track_id: &str,
) -> Vec<TimelineEdit> {
    let placed = view::placed(view::tracks(project), clip_ids);
    let Some(earliest) = placed.iter().map(|(_, clip)| clip.start_us).min() else {
        return Vec::new();
    };
    let delta = delta_us.max(-earliest);
    let moves: Vec<ClipMove> = placed
        .iter()
        .map(|(track, clip)| ClipMove {
            clip_id: clip.id.clone(),
            track_id: destination(track, clip, primary_id, target_track_id),
            start_us: clip.start_us + delta,
        })
        .collect();
    vec![TimelineEdit::MoveClips { moves }]
}

fn destination(track: &Track, clip: &Clip, primary_id: &str, target_track_id: &str) -> String {
    if clip.id == primary_id {
        target_track_id.to_string()
    } else {
        track.id.clone()
    }
}

pub fn trim_clips(
    project: &Project,
    clip_ids: &[String],
    edge: Edge,
    delta_us: Us,
    mode: TrimMode,
) -> Vec<TimelineEdit> {
    if mode == TrimMode::Ripple {
        return ripple::trim(project, clip_ids, edge, delta_us);
    }
    clip_ids
        .iter()
        .map(|clip_id| TimelineEdit::Trim {
            clip_id: clip_id.clone(),
            edge,
            delta_us,
            mode,
        })
        .collect()
}

pub fn slip_clips(clip_ids: &[String], delta_us: Us) -> Vec<TimelineEdit> {
    clip_ids
        .iter()
        .map(|clip_id| TimelineEdit::Slip {
            clip_id: clip_id.clone(),
            delta_us,
        })
        .collect()
}

pub fn split_clips(project: &Project, clip_ids: &[String], at_us: Us) -> Vec<TimelineEdit> {
    view::placed(view::tracks(project), clip_ids)
        .into_iter()
        .filter(|(_, clip)| at_us > clip.start_us && at_us < clip.end_us())
        .map(|(_, clip)| TimelineEdit::Split {
            clip_id: clip.id.clone(),
            at_us,
        })
        .collect()
}

pub fn remove_clips(clip_ids: &[String], ripple: bool) -> Vec<TimelineEdit> {
    clip_ids
        .iter()
        .map(|clip_id| TimelineEdit::RemoveClip {
            clip_id: clip_id.clone(),
            ripple,
        })
        .collect()
}

pub fn set_links(
    project: &Project,
    clip_ids: &[String],
    link_id: Option<String>,
) -> Vec<TimelineEdit> {
    view::placed(view::tracks(project), clip_ids)
        .into_iter()
        .map(|(_, clip)| {
            let mut linked = clip.clone();
            linked.link_id = link_id.clone();
            TimelineEdit::UpdateClip { clip: linked }
        })
        .collect()
}
