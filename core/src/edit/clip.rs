use super::EditError;
use super::command::ClipMove;
use super::rules::{
    clip_taken, ensure_clear, ensure_speed, ensure_unlocked, fit_fades, fresh_id, locate_clip,
    position_of, resolve_id, shift_clips_from, validate_clip,
};
use crate::model::{Clip, ConformMode, Keyframe, Project, Sequence, Stabilisation, Track, Us};
use crate::render::split_keys;
use crate::retime::source_span;
use std::collections::BTreeMap;

type Keyframes = BTreeMap<String, Vec<Keyframe>>;

pub fn add(
    project: &mut Project,
    sequence: &mut Sequence,
    track_id: &str,
    mut clip: Clip,
) -> Result<(), EditError> {
    let track = position_of(&sequence.tracks, "track", track_id, |t| t.id.as_str())?;
    ensure_unlocked(&sequence.tracks[track])?;
    clip.id = resolve_id(project, clip.id, "clip", |_, candidate| {
        clip_taken(sequence, candidate)
    })?;
    validate_clip(&project.media, &sequence.tracks[track], &clip)?;
    if sequence.tracks[track].kind == crate::model::TrackKind::Video
        && let Some(media) = project
            .media
            .iter()
            .find(|media| Some(media.id.as_str()) == clip.media_id.as_deref())
    {
        crate::interpretation::consider_original(&mut sequence.colour_policy, &clip, media);
    }
    insert(&mut sequence.tracks[track], clip)
}

pub fn update(project: &Project, sequence: &mut Sequence, clip: Clip) -> Result<(), EditError> {
    let (track, index) = locate_clip(sequence, &clip.id)?;
    ensure_unlocked(&sequence.tracks[track])?;
    validate_clip(&project.media, &sequence.tracks[track], &clip)?;
    sequence.tracks[track].clips.remove(index);
    insert(&mut sequence.tracks[track], clip)
}

pub fn set_enabled(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    enabled: bool,
) -> Result<(), EditError> {
    let (track, index) = locate_clip(sequence, clip_id)?;
    let mut edited = sequence.tracks[track].clips[index].clone();
    edited.enabled = enabled;
    update(project, sequence, edited)
}

pub fn remove(sequence: &mut Sequence, clip_id: &str, ripple: bool) -> Result<(), EditError> {
    let (track_index, index) = locate_clip(sequence, clip_id)?;
    ensure_unlocked(&sequence.tracks[track_index])?;
    let track = &mut sequence.tracks[track_index];
    let removed = track.clips.remove(index);
    if ripple {
        shift_clips_from(track, removed.end_us(), -removed.duration_us);
    }
    Ok(())
}

pub fn move_all(
    project: &Project,
    sequence: &mut Sequence,
    moves: Vec<ClipMove>,
) -> Result<(), EditError> {
    let mut lifted = Vec::with_capacity(moves.len());
    for ClipMove {
        clip_id,
        track_id,
        start_us,
    } in moves
    {
        let (source, index) = locate_clip(sequence, &clip_id)?;
        let target = position_of(&sequence.tracks, "track", &track_id, |t| t.id.as_str())?;
        ensure_unlocked(&sequence.tracks[source])?;
        ensure_unlocked(&sequence.tracks[target])?;
        let mut clip = sequence.tracks[source].clips.remove(index);
        clip.start_us = start_us;
        lifted.push((target, clip));
    }
    for (target, clip) in lifted {
        validate_clip(&project.media, &sequence.tracks[target], &clip)?;
        insert(&mut sequence.tracks[target], clip)?;
    }
    Ok(())
}

pub fn slip(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    delta_us: Us,
) -> Result<(), EditError> {
    revise(project, sequence, clip_id, |clip| {
        clip.source_in_us = crate::retime::slipped_source(clip, delta_us);
    })
}

pub fn set_speed(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    speed: f32,
) -> Result<(), EditError> {
    retime(
        project,
        sequence,
        clip_id,
        speed,
        ConformMode::RealTime,
        None,
    )
}

pub fn retime(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    speed: f32,
    conform: ConformMode,
    speed_before_conform: Option<f32>,
) -> Result<(), EditError> {
    ensure_speed(speed)?;
    ensure_constant_speed(sequence, clip_id)?;
    revise(project, sequence, clip_id, |clip| {
        clip.duration_us = scaled_duration(clip.duration_us, clip.speed, speed);
        clip.speed = speed;
        clip.conform_mode = conform;
        clip.speed_before_conform = speed_before_conform;
        fit_fades(clip);
    })
}

fn ensure_constant_speed(sequence: &Sequence, clip_id: &str) -> Result<(), EditError> {
    let (track, index) = locate_clip(sequence, clip_id)?;
    if sequence.tracks[track].clips[index].speed_keys.is_empty() {
        return Ok(());
    }
    Err(EditError::Invalid(
        "remove the speed keys before setting a constant speed",
    ))
}

fn scaled_duration(duration_us: Us, from_speed: f32, to_speed: f32) -> Us {
    (duration_us as f64 * f64::from(from_speed) / f64::from(to_speed)).round() as Us
}

pub fn split(
    project: &mut Project,
    sequence: &mut Sequence,
    clip_id: &str,
    at_us: Us,
) -> Result<(), EditError> {
    let (track_index, index) = locate_clip(sequence, clip_id)?;
    ensure_unlocked(&sequence.tracks[track_index])?;
    let clip = &sequence.tracks[track_index].clips[index];
    let offset = at_us - clip.start_us;
    if offset <= 0 || offset >= clip.duration_us {
        return Err(EditError::Invalid("split point must be inside the clip"));
    }
    let right_id = fresh_id(project, "clip", |_, candidate| {
        clip_taken(sequence, candidate)
    });
    let original = sequence.tracks[track_index].clips.remove(index);
    let (left, right) = divide(original, offset, right_id);
    validate_clip(&project.media, &sequence.tracks[track_index], &left)?;
    validate_clip(&project.media, &sequence.tracks[track_index], &right)?;
    let track = &mut sequence.tracks[track_index];
    insert(track, left)?;
    insert(track, right)
}

pub(super) fn revise(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    edit: impl FnOnce(&mut Clip),
) -> Result<(), EditError> {
    let (track_index, index) = locate_clip(sequence, clip_id)?;
    ensure_unlocked(&sequence.tracks[track_index])?;
    let mut clip = sequence.tracks[track_index].clips.remove(index);
    edit(&mut clip);
    validate_clip(&project.media, &sequence.tracks[track_index], &clip)?;
    insert(&mut sequence.tracks[track_index], clip)
}

pub(super) fn insert(track: &mut Track, clip: Clip) -> Result<(), EditError> {
    track.clips.push(clip);
    let index = track.clips.len() - 1;
    ensure_clear(track, index)?;
    track.clips.sort_by_key(|c| c.start_us);
    Ok(())
}

fn divide(clip: Clip, offset: Us, right_id: String) -> (Clip, Clip) {
    let (early_keys, late_keys) = split_keyframes(&clip.keyframes, offset);
    let (early_speed, late_speed) = split_keys(&clip.speed_keys, offset);
    let (early_record, late_record) = split_record(clip.stabilisation.as_ref(), offset);
    let source_before_split = source_span(&clip, offset);
    let (left_in, right_in) = if clip.reversed {
        let source_after_split =
            source_span(&clip, clip.duration_us).saturating_sub(source_before_split);
        (
            clip.source_in_us.saturating_add(source_after_split),
            clip.source_in_us,
        )
    } else {
        (
            clip.source_in_us,
            clip.source_in_us.saturating_add(source_before_split),
        )
    };
    let mut left = Clip {
        duration_us: offset,
        source_in_us: left_in,
        fade_out_us: 0,
        transition_out: None,
        keyframes: early_keys,
        speed_keys: early_speed,
        stabilisation: early_record,
        ..clip.clone()
    };
    let mut right = Clip {
        id: right_id,
        start_us: clip.start_us + offset,
        duration_us: clip.duration_us - offset,
        source_in_us: right_in,
        fade_in_us: 0,
        transition_in: None,
        link_id: clip
            .link_id
            .as_ref()
            .map(|link| format!("{link}@{}", clip.start_us + offset)),
        keyframes: late_keys,
        speed_keys: late_speed,
        stabilisation: late_record,
        ..clip
    };
    fit_fades(&mut left);
    fit_fades(&mut right);
    (left, right)
}

fn split_record(
    record: Option<&Stabilisation>,
    offset: Us,
) -> (Option<Stabilisation>, Option<Stabilisation>) {
    let Some(record) = record else {
        return (None, None);
    };
    let (early, late) = split_keyframes(&record.previous, offset);
    let (early_applied, late_applied) = split_keyframes(&record.applied, offset);
    (
        Some(Stabilisation {
            previous: early,
            applied: early_applied,
        }),
        Some(Stabilisation {
            previous: late,
            applied: late_applied,
        }),
    )
}

fn split_keyframes(keyframes: &Keyframes, offset: Us) -> (Keyframes, Keyframes) {
    let mut early = Keyframes::new();
    let mut late = Keyframes::new();
    for (property, frames) in keyframes {
        let (before, after) = split_keys(frames, offset);
        if !before.is_empty() {
            early.insert(property.clone(), before);
            late.insert(property.clone(), after);
        }
    }
    (early, late)
}
