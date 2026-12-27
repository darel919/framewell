use super::EditError;
use super::clip::revise;
use super::rules::locate_clip;
use crate::model::{Project, Sequence};

pub fn set(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    reversed: bool,
) -> Result<(), EditError> {
    let (track, index) = locate_clip(sequence, clip_id)?;
    let link = sequence.tracks[track].clips[index].link_id.as_deref();
    let ids: Vec<_> = sequence
        .tracks
        .iter()
        .flat_map(|track| &track.clips)
        .filter(|clip| clip.id == clip_id || (link.is_some() && clip.link_id.as_deref() == link))
        .map(|clip| clip.id.clone())
        .collect();
    for id in ids {
        revise(project, sequence, &id, |clip| clip.reversed = reversed)?;
    }
    Ok(())
}
