use super::EditError;
use super::clip;
use super::rules::{INTERPRET_NEEDS_MEDIA, INTERPRET_NEEDS_RATE, locate_clip, not_found};
use crate::model::{ClipKind, ConformMode, Project, Rate, Sequence};

pub fn set_clip_conform(
    project: &mut Project,
    sequence: &mut Sequence,
    clip_id: &str,
    mode: ConformMode,
) -> Result<(), EditError> {
    let (track, index) = locate_clip(sequence, clip_id)?;
    let clip = &sequence.tracks[track].clips[index];
    let interpreting = clip.conform_mode == ConformMode::InterpretAtSequenceRate;
    let (speed, restore) = match mode {
        ConformMode::RealTime if interpreting => (clip.speed_before_conform.unwrap_or(1.0), None),
        ConformMode::RealTime => (clip.speed, None),
        ConformMode::InterpretAtSequenceRate => {
            let restore = if interpreting {
                clip.speed_before_conform
            } else {
                Some(clip.speed)
            };
            (interpreted_speed(project, sequence, clip_id)?, restore)
        }
    };
    clip::retime(project, sequence, clip_id, speed, mode, restore)
}

fn interpreted_speed(
    project: &Project,
    sequence: &Sequence,
    clip_id: &str,
) -> Result<f32, EditError> {
    let (track, index) = locate_clip(sequence, clip_id)?;
    let clip = &sequence.tracks[track].clips[index];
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
    Ok(Rate::of(sequence).speed_for(source) as f32)
}
