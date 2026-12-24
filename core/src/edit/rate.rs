use super::EditError;
use super::rules::{ensure_unlocked, fit_fades, validate_clip};
use crate::model::{Clip, Keyframe, Project, Rate, Us};
use std::collections::BTreeMap;

pub fn set_sequence_rate(
    project: &mut Project,
    fps_num: u32,
    fps_den: u32,
) -> Result<(), EditError> {
    let target =
        Rate::new(fps_num, fps_den).ok_or(EditError::Invalid("frame rate must be positive"))?;
    if !Rate::of(project).same_as(target) {
        requantize(project, target)?;
    }
    project.fps_num = fps_num;
    project.fps_den = fps_den;
    Ok(())
}

fn requantize(project: &mut Project, target: Rate) -> Result<(), EditError> {
    for track in &mut project.tracks {
        if track.clips.is_empty() {
            continue;
        }
        ensure_unlocked(track)?;
        for clip in &mut track.clips {
            snap_clip(clip, target)?;
        }
    }
    for marker in &mut project.markers {
        marker.time_us = target.snap(marker.time_us);
    }
    ensure_clips_fit(project)
}

fn snap_clip(clip: &mut Clip, target: Rate) -> Result<(), EditError> {
    let start = target.snap(clip.start_us);
    let end = target.snap(clip.end_us());
    if end <= start {
        return Err(EditError::Invalid(
            "the new frame rate would shrink a clip to nothing",
        ));
    }
    let duration = end - start;
    scale_keyframes(&mut clip.keyframes, clip.duration_us, duration);
    clip.start_us = start;
    clip.duration_us = duration;
    fit_fades(clip);
    Ok(())
}

fn scale_keyframes(keyframes: &mut BTreeMap<String, Vec<Keyframe>>, from: Us, to: Us) {
    if from <= 0 {
        return;
    }
    for key in keyframes.values_mut().flatten() {
        key.time_us = scale_round(key.time_us, from, to);
    }
}

fn scale_round(value: Us, from: Us, to: Us) -> Us {
    let numerator = 2 * i128::from(value) * i128::from(to) + i128::from(from);
    let denominator = 2 * i128::from(from);
    i64::try_from(numerator.div_euclid(denominator)).unwrap_or(i64::MAX)
}

fn ensure_clips_fit(project: &Project) -> Result<(), EditError> {
    project.tracks.iter().try_for_each(|track| {
        track
            .clips
            .iter()
            .try_for_each(|clip| validate_clip(&project.media, track, clip))
    })
}
