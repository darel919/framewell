use super::EditError;
use super::command::ClipPlacement;
use super::linked::edit_reach;
use super::placement::{ensure_edit_point, place, plan, split_straddler};
use crate::model::{Project, Sequence, Us};

pub fn overwrite_clips(
    project: &mut Project,
    sequence: &mut Sequence,
    at_us: Us,
    placements: Vec<ClipPlacement>,
) -> Result<(), EditError> {
    ensure_edit_point(at_us)?;
    let (targets, duration) = plan(sequence, &placements)?;
    let end_us = at_us + duration;
    let reach = edit_reach(sequence, &targets, |clip| {
        clip.start_us < end_us && clip.end_us() > at_us
    })?;
    for index in reach {
        clear_range(project, sequence, index, at_us, end_us)?;
    }
    place(project, sequence, at_us, placements)
}

fn clear_range(
    project: &mut Project,
    sequence: &mut Sequence,
    track_index: usize,
    from_us: Us,
    to_us: Us,
) -> Result<(), EditError> {
    split_straddler(project, sequence, track_index, from_us)?;
    split_straddler(project, sequence, track_index, to_us)?;
    sequence.tracks[track_index]
        .clips
        .retain(|clip| clip.start_us < from_us || clip.end_us() > to_us);
    Ok(())
}
