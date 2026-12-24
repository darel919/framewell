use super::EditError;
use super::clip;
use super::rules::{INTERPRET_NEEDS_MEDIA, INTERPRET_NEEDS_RATE, locate_clip, not_found};
use crate::model::{ClipKind, ConformMode, Project, Rate};

pub fn set_clip_conform(
    project: &mut Project,
    clip_id: &str,
    mode: ConformMode,
) -> Result<(), EditError> {
    let speed = match mode {
        ConformMode::RealTime => 1.0,
        ConformMode::InterpretAtSequenceRate => interpreted_speed(project, clip_id)?,
    };
    clip::retime(project, clip_id, speed, mode)
}

fn interpreted_speed(project: &Project, clip_id: &str) -> Result<f32, EditError> {
    let (track, index) = locate_clip(project, clip_id)?;
    let clip = &project.tracks[track].clips[index];
    if clip.kind != ClipKind::Media {
        return Err(EditError::Invalid(INTERPRET_NEEDS_MEDIA));
    }
    let media_id = clip
        .media_id
        .as_deref()
        .ok_or(EditError::Invalid("media clip needs a media reference"))?;
    let media = project
        .media
        .iter()
        .find(|m| m.id == media_id)
        .ok_or_else(|| not_found("media", media_id))?;
    let source = media
        .frame_rate
        .ok_or(EditError::Invalid(INTERPRET_NEEDS_RATE))?;
    Ok(Rate::of(project).speed_for(source) as f32)
}
