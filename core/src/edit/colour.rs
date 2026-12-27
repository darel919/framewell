use super::EditError;
use super::clip;
use super::library::mark_source_changed;
use super::rules::{locate_clip, position_of};
use super::sequence;
use crate::interpretation::{consider_timeline, effective_input, recognized_master};
use crate::model::{ColourIntent, InputOverride, PreMapping, Project, Sequence, TrackKind};

pub(super) fn set_master(
    project: &Project,
    sequence: &mut Sequence,
    intent: ColourIntent,
) -> Result<(), EditError> {
    if sequence.colour_policy.legacy && intent == ColourIntent::Automatic {
        return Err(EditError::Invalid(
            "choose an explicit master to upgrade legacy colour",
        ));
    }
    let policy = &mut sequence.colour_policy;
    policy.legacy = false;
    policy.intent = intent;
    if intent == ColourIntent::Automatic {
        consider_timeline(project, sequence);
    } else {
        policy.pending_media_id = None;
    }
    Ok(())
}

pub(super) fn set_graphics_white(sequence: &mut Sequence, nits: u32) -> Result<(), EditError> {
    sequence
        .colour_policy
        .set_graphics_white(nits)
        .map_err(EditError::Invalid)
}

pub(super) fn duplicate_with_master(
    project: &mut Project,
    sequence_id: &str,
    name: String,
    intent: ColourIntent,
    graphics_white_nits: Option<u32>,
) -> Result<(), EditError> {
    sequence::duplicate(project, sequence_id, name)?;
    let slot = sequence::slot(project, &project.active_sequence_id)?;
    let mut copy = project.sequences.remove(slot);
    let result = set_master(project, &mut copy, intent).and_then(|()| {
        graphics_white_nits.map_or(Ok(()), |nits| set_graphics_white(&mut copy, nits))
    });
    project.sequences.insert(slot, copy);
    result
}

pub(super) fn confirm_automatic(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
) -> Result<(), EditError> {
    let policy = &mut sequence.colour_policy;
    if policy.legacy
        || policy.intent != ColourIntent::Automatic
        || policy.automatic_master.is_some()
    {
        return Err(EditError::Invalid("Automatic is not waiting for a source"));
    }
    let (track, index) = locate_clip(sequence, clip_id)?;
    if sequence.tracks[track].kind != TrackKind::Video {
        return Err(EditError::Invalid(
            "choose the video clip awaiting interpretation",
        ));
    }
    let clip = &sequence.tracks[track].clips[index];
    let media_id = clip
        .media_id
        .as_deref()
        .ok_or(EditError::Invalid("clip has no original"))?;
    if sequence.colour_policy.pending_media_id.as_deref() != Some(media_id) {
        return Err(EditError::Invalid(
            "choose the original clip awaiting interpretation",
        ));
    }
    let media = project
        .media
        .iter()
        .find(|media| media.id == media_id && !media.offline)
        .ok_or(EditError::Invalid("the original video is unavailable"))?;
    let master = recognized_master(effective_input(media, clip).signal).ok_or(
        EditError::Invalid("choose a supported input interpretation or an explicit master"),
    )?;
    let policy = &mut sequence.colour_policy;
    policy.automatic_master = Some(master);
    policy.origin_media_id = policy.pending_media_id.take();
    Ok(())
}

pub(super) fn set_asset_input(
    project: &mut Project,
    media_id: &str,
    input: Option<InputOverride>,
    assumption: bool,
) -> Result<(), EditError> {
    let slot = position_of(&project.media, "media", media_id, |media| media.id.as_str())?;
    let media = &mut project.media[slot];
    if assumption {
        media.accepted_input = input;
    } else {
        media.input_override = input;
    }
    mark_source_changed(project, media_id);
    crate::interpretation::refresh_pending_for_media(project, media_id);
    Ok(())
}

pub(super) fn set_clip_input(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    input: Option<InputOverride>,
) -> Result<(), EditError> {
    clip::revise(project, sequence, clip_id, |clip| {
        clip.input_override = input
    })
}

pub(super) fn set_pre_mapping(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    mapping: PreMapping,
) -> Result<(), EditError> {
    if !mapping.is_valid() {
        return Err(EditError::Invalid("invalid pre-mapping values"));
    }
    clip::revise(project, sequence, clip_id, |clip| {
        clip.pre_mapping = mapping
    })
}
