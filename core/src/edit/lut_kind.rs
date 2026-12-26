use super::EditError;
use super::clip;
use super::rules::locate_clip;
use crate::model::{LutKind, Project, Sequence};

pub fn set(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    kind: LutKind,
) -> Result<(), EditError> {
    let (track, index) = locate_clip(sequence, clip_id)?;
    let mut edited = sequence.tracks[track].clips[index].clone();
    edited.lut_kind = kind;
    clip::update(project, sequence, edited)
}
