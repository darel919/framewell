use super::EditError;
use super::command::{Edge, TrimMode};
use super::rules::{
    ensure_clear, ensure_unlocked, fit_fades, locate_clip, shift_clips_from, validate_clip,
};
use crate::model::{Clip, Easing, Keyframe, Media, Project, Sequence, Track, Us};
use crate::render::split_keys;
use crate::retime::source_span;

pub fn trim(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    edge: Edge,
    delta_us: Us,
    mode: TrimMode,
) -> Result<(), EditError> {
    let (track_index, index) = locate_clip(sequence, clip_id)?;
    let media = &project.media;
    let track = &mut sequence.tracks[track_index];
    ensure_unlocked(track)?;
    match mode {
        TrimMode::Normal => trim_single(media, track, index, edge, delta_us, false),
        TrimMode::Ripple => trim_single(media, track, index, edge, delta_us, true),
        TrimMode::Roll => roll(media, track, index, edge, delta_us),
    }
}

fn trim_single(
    media: &[Media],
    track: &mut Track,
    index: usize,
    edge: Edge,
    delta: Us,
    ripple: bool,
) -> Result<(), EditError> {
    let original_end = track.clips[index].end_us();
    let mut clip = track.clips[index].clone();
    move_edge(&mut clip, edge, delta, ripple);
    fit_fades(&mut clip);
    validate_clip(media, track, &clip)?;
    if ripple {
        shift_clips_from(track, original_end, clip.end_us() - original_end);
    }
    track.clips[index] = clip;
    ensure_clear(track, index)?;
    track.clips.sort_by_key(|c| c.start_us);
    Ok(())
}

fn move_edge(clip: &mut Clip, edge: Edge, delta: Us, ripple: bool) {
    match edge {
        Edge::Start => move_start(clip, delta, ripple),
        Edge::End => move_end(clip, delta),
    }
}

pub(crate) fn move_end(clip: &mut Clip, delta: Us) {
    let span = clip.reversed.then(|| source_span(clip, clip.duration_us));
    clip.duration_us += delta;
    if clip.duration_us > 0
        && clip
            .speed_keys
            .last()
            .is_some_and(|key| key.time_us > clip.duration_us)
    {
        clip.speed_keys = split_keys(&clip.speed_keys, clip.duration_us).0;
    }
    if let Some(span) = span {
        let shift = span.saturating_sub(source_span(clip, clip.duration_us));
        clip.source_in_us = clip.source_in_us.saturating_add(shift);
    }
}

pub(crate) fn move_start(clip: &mut Clip, delta: Us, ripple: bool) {
    let removed = source_span(clip, delta.max(0));
    let span = clip.reversed.then(|| source_span(clip, clip.duration_us));
    clip.speed_keys = head_keys(&clip.speed_keys, delta);
    if !ripple {
        clip.start_us += delta;
    }
    clip.duration_us -= delta;
    let added = if delta >= 0 {
        removed
    } else {
        source_span(clip, delta)
    };
    let shift = span.map_or(added, |span| {
        span.saturating_sub(added)
            .saturating_sub(source_span(clip, clip.duration_us))
    });
    clip.source_in_us = clip.source_in_us.saturating_add(shift);
}

fn head_keys(keys: &[Keyframe], delta: Us) -> Vec<Keyframe> {
    match delta.cmp(&0) {
        std::cmp::Ordering::Greater => split_keys(keys, delta).1,
        std::cmp::Ordering::Equal => keys.to_vec(),
        std::cmp::Ordering::Less => extended_head(keys, -delta),
    }
}

fn extended_head(keys: &[Keyframe], extension: Us) -> Vec<Keyframe> {
    let Some(first) = keys.first() else {
        return Vec::new();
    };
    let held = Keyframe {
        time_us: 0,
        value: first.value,
        out_easing: Easing::Hold,
        ..Keyframe::default()
    };
    std::iter::once(held)
        .chain(keys.iter().map(|key| Keyframe {
            time_us: key.time_us + extension,
            ..key.clone()
        }))
        .collect()
}

fn roll(
    media: &[Media],
    track: &mut Track,
    index: usize,
    edge: Edge,
    delta: Us,
) -> Result<(), EditError> {
    let neighbour = touching_index(track, index, edge).ok_or(EditError::Invalid(
        "roll needs an adjacent clip on that edge",
    ))?;
    let (left, right) = match edge {
        Edge::Start => (neighbour, index),
        Edge::End => (index, neighbour),
    };
    let mut left_clip = track.clips[left].clone();
    let mut right_clip = track.clips[right].clone();
    move_end(&mut left_clip, delta);
    move_start(&mut right_clip, delta, false);
    fit_fades(&mut left_clip);
    fit_fades(&mut right_clip);
    validate_clip(media, track, &left_clip)?;
    validate_clip(media, track, &right_clip)?;
    track.clips[left] = left_clip;
    track.clips[right] = right_clip;
    ensure_clear(track, left)?;
    ensure_clear(track, right)?;
    track.clips.sort_by_key(|c| c.start_us);
    Ok(())
}

fn touching_index(track: &Track, index: usize, edge: Edge) -> Option<usize> {
    let clip = &track.clips[index];
    track.clips.iter().position(|other| match edge {
        Edge::Start => other.end_us() == clip.start_us,
        Edge::End => other.start_us == clip.end_us(),
    })
}
