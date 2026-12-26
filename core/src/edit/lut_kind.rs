use super::EditError;
use super::clip;
use super::rules::locate_clip;
use crate::model::{LutColourSpace, LutKind, Project, Sequence};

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

pub fn set_colour_space(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    space: LutColourSpace,
) -> Result<(), EditError> {
    let (track, index) = locate_clip(sequence, clip_id)?;
    let mut edited = sequence.tracks[track].clips[index].clone();
    edited.lut_colour_space = space;
    clip::update(project, sequence, edited)
}
