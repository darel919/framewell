use super::clipboard::Clipboard;
use super::groups::{AttributeGroup, supports_speed};
use super::property;
use crate::edit::TimelineEdit;
use crate::interaction::{selection, view};
use crate::model::{Clip, GradeDomain, Project};
use crate::render::effects::keyframeable_ids;
use std::collections::HashSet;

pub fn paste_attributes(
    project: &Project,
    selected: &HashSet<String>,
    linked: bool,
    source: &Clipboard,
    groups: &[AttributeGroup],
) -> Vec<TimelineEdit> {
    let tracks = view::tracks(project);
    selection::selected_targets(tracks, selected, linked)
        .iter()
        .filter_map(|id| view::clip(tracks, id))
        .flat_map(|target| paste_onto(target, source, groups))
        .collect()
}

fn paste_onto(target: &Clip, source: &Clipboard, groups: &[AttributeGroup]) -> Vec<TimelineEdit> {
    let domain = source.grade_domain();
    let pasted = groups.iter().fold(target.clone(), |clip, group| {
        apply_group(clip, &source.clip, domain, *group)
    });
    let mut edits = Vec::new();
    if pasted != *target {
        edits.push(TimelineEdit::UpdateClip { clip: pasted });
    }
    if groups.contains(&AttributeGroup::Speed) && speed_pastes(&source.clip, target) {
        edits.push(TimelineEdit::SetSpeed {
            clip_id: target.id.clone(),
            speed: source.clip.speed,
        });
    }
    edits
}

fn apply_group(clip: Clip, source: &Clip, domain: GradeDomain, group: AttributeGroup) -> Clip {
    match group {
        AttributeGroup::Color => Clip {
            color: source.color.clone(),
            grade_domain: Some(domain),
            ..clip
        },
        AttributeGroup::Lut if source.lut_kind.is_look() && clip.lut_kind.is_look() => Clip {
            lut_path: source.lut_path.clone(),
            lut_intensity: source.lut_intensity,
            lut_kind: source.lut_kind,
            lut_colour_space: source.lut_colour_space,
            ..clip
        },
        AttributeGroup::Lut => clip,
        AttributeGroup::Grain => Clip {
            film_grain: source.film_grain,
            ..clip
        },
        AttributeGroup::Audio => Clip {
            gain_db: source.gain_db,
            pan: source.pan,
            audio_effects: source.audio_effects.clone(),
            ..clip
        },
        AttributeGroup::Speed => clip,
        keyframed => copy_keyframes(clip, source, keyframed.keyframe_keys()),
    }
}

fn copy_keyframes(mut clip: Clip, source: &Clip, keys: &'static [&'static str]) -> Clip {
    let known = keyframeable_ids();
    for key in keys.iter().copied().filter(|key| known.contains(key)) {
        copy_property(&mut clip, source, key);
    }
    clip
}

fn copy_property(clip: &mut Clip, source: &Clip, key: &str) {
    if let Some(value) = property::read(&source.transform, key) {
        property::write(&mut clip.transform, key, value);
    }
    match source.keyframes.get(key) {
        Some(frames) if !frames.is_empty() => {
            clip.keyframes.insert(key.to_string(), frames.clone());
        }
        _ => {
            clip.keyframes.remove(key);
        }
    }
}

fn speed_pastes(source: &Clip, target: &Clip) -> bool {
    supports_speed(source) && supports_speed(target) && source.speed != target.speed
}
