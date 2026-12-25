use super::EditError;
use super::clip;
use super::rules::locate_clip;
use crate::model::{ClipKind, Project, Sequence, SourceProfile};

const PROFILE_NEEDS_MEDIA: &str = "only media clips carry a source profile";

pub fn set(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    profile: SourceProfile,
) -> Result<(), EditError> {
    let (track, index) = locate_clip(sequence, clip_id)?;
    let mut edited = sequence.tracks[track].clips[index].clone();
    if edited.kind != ClipKind::Media {
        return Err(EditError::Invalid(PROFILE_NEEDS_MEDIA));
    }
    edited.source_profile = profile;
    clip::update(project, sequence, edited)
}
