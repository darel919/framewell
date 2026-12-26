use super::EditError;
use super::clip::insert;
use super::rate::scale_key_times;
use super::rules::{ensure_speed, ensure_unlocked, fit_fades, locate_clip, validate_clip};
use crate::model::{Clip, EasePreset, Easing, Keyframe, Project, Sequence, Us};
use crate::retime::{source_span, speed_curve};

pub fn set_key(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    timeline_us: Us,
    speed: f32,
    preset: EasePreset,
) -> Result<(), EditError> {
    ensure_speed(speed)?;
    edit_keys(
        project,
        sequence,
        clip_id,
        Some(timeline_us),
        |keys, offset| {
            upsert(keys, speed_key(offset, speed, preset));
            Ok(())
        },
    )
}

pub fn remove_key(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    timeline_us: Us,
) -> Result<(), EditError> {
    edit_keys(
        project,
        sequence,
        clip_id,
        Some(timeline_us),
        |keys, offset| {
            let index = keys
                .iter()
                .position(|key| key.time_us == offset)
                .ok_or(EditError::Invalid("no speed key at the playhead"))?;
            keys.remove(index);
            Ok(())
        },
    )
}

pub fn clear(project: &Project, sequence: &mut Sequence, clip_id: &str) -> Result<(), EditError> {
    edit_keys(project, sequence, clip_id, None, |keys, _| {
        keys.clear();
        Ok(())
    })
}

fn edit_keys(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    timeline_us: Option<Us>,
    edit: impl FnOnce(&mut Vec<Keyframe>, Us) -> Result<(), EditError>,
) -> Result<(), EditError> {
    let (track_index, index) = locate_clip(sequence, clip_id)?;
    ensure_unlocked(&sequence.tracks[track_index])?;
    let mut clip = sequence.tracks[track_index].clips.remove(index);
    let offset = timeline_us.unwrap_or(clip.start_us) - clip.start_us;
    if !(0..=clip.duration_us).contains(&offset) {
        return Err(EditError::Invalid("the playhead must be inside the clip"));
    }
    let source = source_span(&clip, clip.duration_us);
    edit(&mut clip.speed_keys, offset)?;
    fit_duration(&mut clip, source)?;
    fit_fades(&mut clip);
    validate_clip(&project.media, &sequence.tracks[track_index], &clip)?;
    insert(&mut sequence.tracks[track_index], clip)
}

fn fit_duration(clip: &mut Clip, source_us: Us) -> Result<(), EditError> {
    clip.duration_us = speed_curve(clip).timeline_for_source(source_us);
    let last = clip.speed_keys.last().map_or(0, |key| key.time_us);
    if last <= clip.duration_us {
        return Ok(());
    }
    let original = clip.speed_keys.clone();
    let mut low = (original.len() as Us - 1).max(1);
    let mut high = last;
    while low < high {
        let mid = low + (high - low + 1) / 2;
        fit_key_times(clip, &original, last, mid);
        if source_span(clip, mid) > source_us {
            high = mid - 1;
        } else {
            low = mid;
        }
    }
    fit_key_times(clip, &original, last, low);
    if source_span(clip, low) > source_us {
        return Err(EditError::Invalid("clip is too short for these speed keys"));
    }
    clip.duration_us = low;
    Ok(())
}

fn fit_key_times(clip: &mut Clip, original: &[Keyframe], last: Us, duration: Us) {
    clip.speed_keys.clone_from_slice(original);
    scale_key_times(&mut clip.speed_keys, last, duration);
    let mut earliest = 0;
    let first_latest = duration + 1 - original.len() as Us;
    for (latest, key) in (first_latest..).zip(clip.speed_keys.iter_mut()) {
        key.time_us = key.time_us.clamp(earliest, latest);
        earliest = key.time_us + 1;
    }
}

fn speed_key(time_us: Us, speed: f32, preset: EasePreset) -> Keyframe {
    match preset.handles() {
        Some(handles) => Keyframe {
            time_us,
            value: speed,
            out_x: handles.out_x,
            out_y: handles.out_y,
            in_x: handles.in_x,
            in_y: handles.in_y,
            out_easing: Easing::Bezier,
        },
        None => Keyframe {
            time_us,
            value: speed,
            out_easing: Easing::Hold,
            ..Keyframe::default()
        },
    }
}

fn upsert(keys: &mut Vec<Keyframe>, key: Keyframe) {
    match keys.binary_search_by_key(&key.time_us, |existing| existing.time_us) {
        Ok(index) => keys[index] = key,
        Err(index) => keys.insert(index, key),
    }
}
