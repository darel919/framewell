use super::EditError;
use super::command::ClipPlacement;
use super::linked::edit_reach;
use super::placement::{ensure_edit_point, place, plan, split_straddler};
use crate::model::{Project, Us};

pub fn overwrite_clips(
    project: &mut Project,
    at_us: Us,
    placements: Vec<ClipPlacement>,
) -> Result<(), EditError> {
    ensure_edit_point(at_us)?;
    let (targets, duration) = plan(project, &placements)?;
    let end_us = at_us + duration;
    let reach = edit_reach(project, &targets, |clip| {
        clip.start_us < end_us && clip.end_us() > at_us
    })?;
    for index in reach {
        clear_range(project, index, at_us, end_us)?;
    }
    place(project, at_us, placements)
}

fn clear_range(
    project: &mut Project,
    track_index: usize,
    from_us: Us,
    to_us: Us,
) -> Result<(), EditError> {
    split_straddler(project, track_index, from_us)?;
    split_straddler(project, track_index, to_us)?;
    project.tracks[track_index]
        .clips
        .retain(|clip| clip.start_us < from_us || clip.end_us() > to_us);
    Ok(())
}
