use super::{EditError, clip::revise, rules::locate_clip};
use crate::model::{BackgroundMatte, ClipKind, Project, Sequence, TrackKind};
use crate::reference::timeline::selection::media_of;

pub(super) fn set(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    matte: Option<BackgroundMatte>,
) -> Result<(), EditError> {
    if let Some(matte) = &matte {
        let (track, index) = locate_clip(sequence, clip_id)?;
        let track = sequence
            .tracks
            .get(track)
            .ok_or(EditError::Invalid("Clip track is missing"))?;
        let clip = track
            .clips
            .get(index)
            .ok_or(EditError::Invalid("Clip is missing"))?;
        let media = media_of(project, clip).ok_or(EditError::Invalid("Clip source is missing"))?;
        if track.kind != TrackKind::Video
            || clip.kind != ClipKind::Media
            || crate::matting::validate_reference(media, matte).is_err()
        {
            return Err(EditError::Invalid(
                "Background masks no longer match this clip",
            ));
        }
    }
    revise(project, sequence, clip_id, |clip| {
        clip.background_matte = matte
    })
}
