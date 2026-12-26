use super::EditError;
use super::clip;
use super::command::ClipPlacement;
use super::rules::position_of;
use crate::model::{Project, Sequence, Us};

pub fn ensure_edit_point(at_us: Us) -> Result<(), EditError> {
    if at_us < 0 {
        return Err(EditError::Invalid("edit point must not be negative"));
    }
    Ok(())
}

pub fn plan(
    sequence: &Sequence,
    placements: &[ClipPlacement],
) -> Result<(Vec<usize>, Us), EditError> {
    let Some(first) = placements.first() else {
        return Err(EditError::Invalid("nothing to place"));
    };
    let duration = first.clip.duration_us;
    if duration <= 0 {
        return Err(EditError::Invalid("clip duration must be positive"));
    }
    if placements.iter().any(|p| p.clip.duration_us != duration) {
        return Err(EditError::Invalid("placed clips must share one duration"));
    }
    let mut tracks = Vec::with_capacity(placements.len());
    for placement in placements {
        let index = position_of(&sequence.tracks, "track", &placement.track_id, |t| {
            t.id.as_str()
        })?;
        if tracks.contains(&index) {
            return Err(EditError::Invalid("each track takes one placed clip"));
        }
        tracks.push(index);
    }
    Ok((tracks, duration))
}

pub fn place(
    project: &mut Project,
    sequence: &mut Sequence,
    at_us: Us,
    placements: Vec<ClipPlacement>,
) -> Result<(), EditError> {
    for ClipPlacement { track_id, mut clip } in placements {
        clip.start_us = at_us;
        clip::add(project, sequence, &track_id, clip)?;
    }
    Ok(())
}

pub fn split_straddler(
    project: &mut Project,
    sequence: &mut Sequence,
    track_index: usize,
    at_us: Us,
) -> Result<(), EditError> {
    let straddler = sequence.tracks[track_index]
        .clips
        .iter()
        .find(|c| c.start_us < at_us && at_us < c.end_us())
        .map(|c| c.id.clone());
    match straddler {
        Some(clip_id) => clip::split(project, sequence, &clip_id, at_us),
        None => Ok(()),
    }
}
