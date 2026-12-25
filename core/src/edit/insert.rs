use super::EditError;
use super::command::ClipPlacement;
use super::linked::edit_reach;
use super::placement::{ensure_edit_point, place, plan, split_straddler};
use super::rules::shift_clips_from;
use crate::model::{Project, Sequence, Us};

pub fn insert_clips(
    project: &mut Project,
    sequence: &mut Sequence,
    at_us: Us,
    placements: Vec<ClipPlacement>,
) -> Result<(), EditError> {
    ensure_edit_point(at_us)?;
    let (targets, duration) = plan(sequence, &placements)?;
    let reach = edit_reach(sequence, &targets, |clip| clip.end_us() > at_us)?;
    for index in reach {
        split_straddler(project, sequence, index, at_us)?;
        shift_clips_from(&mut sequence.tracks[index], at_us, duration);
    }
    place(project, sequence, at_us, placements)
}
