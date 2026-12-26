use super::EditError;
use super::clip::insert;
use super::rules::{ensure_speed, ensure_unlocked, fit_fades, locate_clip, validate_clip};
use crate::model::{EasePreset, Easing, Keyframe, Project, Sequence, Us};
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
    edit_keys(project, sequence, clip_id, timeline_us, |keys, offset| {
        upsert(keys, speed_key(offset, speed, preset));
        Ok(())
    })
}

pub fn remove_key(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    timeline_us: Us,
) -> Result<(), EditError> {
    edit_keys(project, sequence, clip_id, timeline_us, |keys, offset| {
        let index = keys
            .iter()
            .position(|key| key.time_us == offset)
            .ok_or(EditError::Invalid("no speed key at the playhead"))?;
        keys.remove(index);
        Ok(())
    })
}

fn edit_keys(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    timeline_us: Us,
    edit: impl FnOnce(&mut Vec<Keyframe>, Us) -> Result<(), EditError>,
) -> Result<(), EditError> {
    let (track_index, index) = locate_clip(sequence, clip_id)?;
    ensure_unlocked(&sequence.tracks[track_index])?;
    let mut clip = sequence.tracks[track_index].clips.remove(index);
    let offset = timeline_us - clip.start_us;
    if !(0..=clip.duration_us).contains(&offset) {
        return Err(EditError::Invalid("the playhead must be inside the clip"));
    }
    let source = source_span(&clip, clip.duration_us);
    edit(&mut clip.speed_keys, offset)?;
    clip.duration_us = speed_curve(&clip).timeline_for_source(source);
    fit_fades(&mut clip);
    validate_clip(&project.media, &sequence.tracks[track_index], &clip)?;
    insert(&mut sequence.tracks[track_index], clip)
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
