use super::library::add_media;
use super::rules::{ensure_unlocked, fit_fades, fresh_id, locate_clip, not_found};
use super::{EditError, clip, track};
use crate::model::{
    Clip, Media, MediaKind, Project, Sequence, TrackKind, TrackRole, Us, VoiceoverTake,
    VoiceoverTakes,
};

const EMPTY: &str = "The take is too short to add to the timeline";
const OUT_OF_RANGE: &str = "The take would fall outside the timeline";
const WAV_HEADER_BYTES: u64 = 44;

pub(super) struct Recording {
    pub clip_id: Option<String>,
    pub anchor_us: Us,
    pub offset_us: Us,
    pub track_name: String,
    pub media: Media,
}

pub(super) fn record(
    project: &mut Project,
    sequence: &mut Sequence,
    request: Recording,
) -> Result<(), EditError> {
    let Recording {
        clip_id,
        anchor_us,
        offset_us,
        track_name,
        mut media,
    } = request;
    let target = clip_id
        .as_deref()
        .map(|id| voiceover_clip(sequence, id))
        .transpose()?;
    let anchor_us = target
        .as_ref()
        .and_then(|clip| clip.voiceover.as_ref())
        .map_or(anchor_us, |group| group.anchor_us)
        .max(0);
    let media_id = fresh_id(project, "media", |p, id| p.media.iter().any(|m| m.id == id));
    media.id = media_id.clone();
    media.kind = MediaKind::Audio;
    media.has_audio = true;
    media.duration_us = recording_duration(media.size_bytes)?;
    let take = placement(media_id, anchor_us, offset_us, media.duration_us)?;
    let name = media.name.clone();
    add_media(project, media)?;

    if let Some(mut target) = target {
        if let Some(group) = target.voiceover.as_mut() {
            group.takes.push(take);
        }
        return clip::update(project, sequence, target);
    }
    let added = Clip {
        media_id: Some(take.media_id.clone()),
        name,
        start_us: take.start_us,
        source_in_us: take.source_in_us,
        duration_us: take.duration_us,
        voiceover: Some(VoiceoverTakes {
            anchor_us,
            takes: vec![take],
        }),
        ..Clip::default()
    };
    add_narration(project, sequence, track_name, added)
}

fn recording_duration(bytes: u64) -> Result<Us, EditError> {
    let frames = bytes.saturating_sub(WAV_HEADER_BYTES) / 2;
    let sample_rate = u64::from(crate::audio::loopback::SAMPLE_RATE);
    Us::try_from(frames.saturating_mul(1_000_000) / sample_rate)
        .map_err(|_| EditError::Invalid(EMPTY))
}

fn placement(
    media_id: String,
    anchor_us: Us,
    offset_us: Us,
    recorded_us: Us,
) -> Result<VoiceoverTake, EditError> {
    let start = anchor_us
        .checked_sub(offset_us)
        .ok_or(EditError::Invalid(OUT_OF_RANGE))?;
    let source_in_us = start.saturating_neg().max(0);
    let duration_us = recorded_us.saturating_sub(source_in_us);
    if duration_us <= 0 {
        return Err(EditError::Invalid(EMPTY));
    }
    let start_us = start.max(0);
    check_end(start_us, duration_us)?;
    Ok(VoiceoverTake {
        media_id,
        start_us,
        source_in_us,
        duration_us,
    })
}

fn add_narration(
    project: &mut Project,
    sequence: &mut Sequence,
    name: String,
    clip: Clip,
) -> Result<(), EditError> {
    let id = fresh_id(project, "track", |_, id| {
        sequence.tracks.iter().any(|t| t.id == id)
    });
    track::add(project, sequence, id.clone(), TrackKind::Audio, name)?;
    if let Some(added) = sequence.tracks.last_mut() {
        added.role = TrackRole::Narration;
    }
    clip::add(project, sequence, &id, clip)
}

fn voiceover_clip(sequence: &Sequence, id: &str) -> Result<Clip, EditError> {
    let (track, index) = locate_clip(sequence, id)?;
    let track = sequence
        .tracks
        .get(track)
        .ok_or_else(|| not_found("voiceover track", id))?;
    ensure_unlocked(track)?;
    let clip = track
        .clips
        .get(index)
        .ok_or_else(|| not_found("voiceover", id))?;
    if clip.voiceover.is_none() {
        return Err(not_found("voiceover", id));
    }
    Ok(clip.clone())
}

pub(super) fn select(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    media_id: &str,
) -> Result<(), EditError> {
    let mut target = voiceover_clip(sequence, clip_id)?;
    switch_source(project, &mut target, media_id)?;
    clip::update(project, sequence, target)
}

fn switch_source(project: &Project, clip: &mut Clip, media_id: &str) -> Result<(), EditError> {
    if clip.media_id.as_deref() == Some(media_id) {
        return Ok(());
    }
    let group = clip
        .voiceover
        .as_ref()
        .ok_or_else(|| not_found("voiceover", &clip.id))?;
    let find = |id: &str| {
        group
            .takes
            .iter()
            .find(|take| take.media_id == id)
            .ok_or_else(|| not_found("voiceover take", id))
    };
    let previous = find(clip.media_id.as_deref().unwrap_or_default())?;
    let next = find(media_id)?;
    let media = project
        .media
        .iter()
        .find(|item| item.id == media_id)
        .ok_or_else(|| not_found("media", media_id))?;
    if clip.source_in_us == previous.source_in_us
        && clip.duration_us == previous.duration_us
        && (clip.speed - 1.0).abs() < f32::EPSILON
        && clip.speed_keys.is_empty()
        && !clip.reversed
    {
        clip.duration_us = next.duration_us;
    }
    clip.start_us = clip
        .start_us
        .saturating_sub(previous.start_us)
        .saturating_add(next.start_us);
    clip.source_in_us = clip
        .source_in_us
        .saturating_sub(previous.source_in_us)
        .saturating_add(next.source_in_us);
    check_end(clip.start_us, clip.duration_us)?;
    clip.media_id = Some(media_id.to_owned());
    clip.name.clone_from(&media.name);
    fit_fades(clip);
    Ok(())
}

fn check_end(start: Us, duration: Us) -> Result<(), EditError> {
    start
        .checked_add(duration)
        .map(|_| ())
        .ok_or(EditError::Invalid(OUT_OF_RANGE))
}

pub(super) fn delete(
    project: &mut Project,
    sequence: &mut Sequence,
    clip_id: &str,
    media_id: &str,
) -> Result<(), EditError> {
    let mut target = voiceover_clip(sequence, clip_id)?;
    let group = target
        .voiceover
        .as_ref()
        .ok_or_else(|| not_found("voiceover", clip_id))?;
    if !group.takes.iter().any(|take| take.media_id == media_id) {
        return Err(not_found("voiceover take", media_id));
    }
    if group.takes.len() == 1 {
        clip::remove(sequence, clip_id, false)?;
    } else {
        if target.media_id.as_deref() == Some(media_id) {
            let fallback = group
                .takes
                .iter()
                .find(|take| take.media_id != media_id)
                .ok_or_else(|| not_found("alternate take", media_id))?
                .media_id
                .clone();
            switch_source(project, &mut target, &fallback)?;
        }
        if let Some(group) = target.voiceover.as_mut() {
            group.takes.retain(|take| take.media_id != media_id);
        }
        clip::update(project, sequence, target)?;
    }
    if !super::voiceover_history::uses_media(sequence, media_id)
        && !project
            .sequences
            .iter()
            .any(|seq| super::voiceover_history::uses_media(seq, media_id))
    {
        project.media.retain(|media| media.id != media_id);
    }
    Ok(())
}
