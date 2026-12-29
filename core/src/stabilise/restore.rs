use super::apply::STABILISED;
use crate::model::{Clip, Keyframe, Stabilisation};
use crate::render::keyframe_value;

pub(super) fn restored(clip: &Clip) -> Clip {
    let Some(record) = &clip.stabilisation else {
        return clip.clone();
    };
    let mut restored = clip.clone();
    for property in STABILISED {
        match restored_keys(clip, record, property) {
            Some(keys) => {
                restored.keyframes.insert(property.to_owned(), keys);
            }
            None => {
                restored.keyframes.remove(property);
            }
        }
    }
    restored.stabilisation = None;
    restored
}

fn restored_keys(clip: &Clip, record: &Stabilisation, property: &str) -> Option<Vec<Keyframe>> {
    let previous = record.previous.get(property);
    let (Some(current), Some(applied)) =
        (clip.keyframes.get(property), record.applied.get(property))
    else {
        return previous.cloned();
    };
    if current == applied {
        return previous.cloned();
    }
    let fixed = match property {
        "x" => clip.transform.x,
        "y" => clip.transform.y,
        "scale" => clip.transform.scale,
        "rotation" => clip.transform.rotation,
        _ => 0.0,
    };
    let keys = current.iter().map(|key| {
        let before = previous.map_or(fixed, |keys| keyframe_value(keys, key.time_us, fixed));
        let stabilised = keyframe_value(applied, key.time_us, fixed);
        let value = if property == "scale" && stabilised != 0.0 {
            before * key.value / stabilised
        } else {
            before + key.value - stabilised
        };
        Keyframe {
            value,
            ..key.clone()
        }
    });
    Some(keys.collect())
}
