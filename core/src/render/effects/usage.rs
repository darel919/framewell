use crate::model::{Clip, ColorGrade, Transform};

const OPACITY_KEY: &str = "opacity";

pub(super) fn has_grade(clip: &Clip) -> bool {
    let mut grade = clip.color.clone();
    grade.curve.clear();
    grade != ColorGrade::default()
}

pub(super) fn has_curve(clip: &Clip) -> bool {
    !clip.color.curve.is_empty()
}

pub(super) fn has_lut(clip: &Clip) -> bool {
    clip.lut_path.is_some()
}

pub(super) fn has_chroma_key(clip: &Clip) -> bool {
    clip.chroma_key.is_some()
}

pub(super) fn has_mask(clip: &Clip) -> bool {
    clip.mask.is_some()
}

pub(super) fn has_grain(clip: &Clip) -> bool {
    clip.film_grain.is_some()
}

pub(super) fn has_geometry(clip: &Clip) -> bool {
    let mut transform = clip.transform.clone();
    transform.opacity = 1.0;
    transform != Transform::default() || animates_geometry(clip)
}

pub(super) fn has_opacity(clip: &Clip) -> bool {
    clip.transform.opacity != 1.0 || animates(clip, OPACITY_KEY)
}

pub(super) fn has_fade(clip: &Clip) -> bool {
    clip.fade_in_us > 0 || clip.fade_out_us > 0
}

pub(super) fn has_transition(clip: &Clip) -> bool {
    clip.transition_in.is_some() || clip.transition_out.is_some()
}

fn animates(clip: &Clip, key: &str) -> bool {
    clip.keyframes.get(key).is_some_and(|f| !f.is_empty())
}

fn animates_geometry(clip: &Clip) -> bool {
    let keyframes = &clip.keyframes;
    keyframes
        .iter()
        .any(|(key, frames)| key != OPACITY_KEY && !frames.is_empty())
}
