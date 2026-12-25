use crate::model::{Clip, ColorGrade, Transform};

const OPACITY_KEY: &str = "opacity";

type Usage = (&'static str, fn(&Clip) -> bool);

const USAGES: [Usage; 10] = [
    ("grade", has_grade),
    ("curve", has_curve),
    ("lut", has_lut),
    ("chromaKey", has_chroma_key),
    ("mask", has_mask),
    ("grain", has_grain),
    ("geometry", has_geometry),
    ("opacity", has_opacity),
    ("fade", has_fade),
    ("transition", has_transition),
];

pub fn unavailable_effects(
    clip: &Clip,
    fallback_active: bool,
    adjustment_layers_above: &[Clip],
) -> Vec<&'static str> {
    if !fallback_active {
        return Vec::new();
    }
    let covered: Vec<&Clip> = std::iter::once(clip)
        .chain(adjustment_layers_above)
        .collect();
    USAGES
        .iter()
        .filter(|(_, uses)| covered.iter().any(|&layer| uses(layer)))
        .map(|&(id, _)| id)
        .collect()
}

pub fn fault_reason(message: Option<&str>, kind: &str) -> String {
    message
        .filter(|text| !text.trim().is_empty())
        .unwrap_or(kind)
        .to_owned()
}

fn has_grade(clip: &Clip) -> bool {
    let mut grade = clip.color.clone();
    grade.curve.clear();
    grade != ColorGrade::default()
}

fn has_curve(clip: &Clip) -> bool {
    !clip.color.curve.is_empty()
}

fn has_lut(clip: &Clip) -> bool {
    clip.lut_path.is_some()
}

fn has_chroma_key(clip: &Clip) -> bool {
    clip.chroma_key.is_some()
}

fn has_mask(clip: &Clip) -> bool {
    clip.mask.is_some()
}

fn has_grain(clip: &Clip) -> bool {
    clip.film_grain.is_some()
}

fn has_geometry(clip: &Clip) -> bool {
    let mut transform = clip.transform.clone();
    transform.opacity = 1.0;
    transform != Transform::default() || animates_geometry(clip)
}

fn has_opacity(clip: &Clip) -> bool {
    clip.transform.opacity != 1.0 || animates(clip, OPACITY_KEY)
}

fn has_fade(clip: &Clip) -> bool {
    clip.fade_in_us > 0 || clip.fade_out_us > 0
}

fn has_transition(clip: &Clip) -> bool {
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
