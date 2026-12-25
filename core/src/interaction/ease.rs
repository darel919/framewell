use crate::edit::TimelineEdit;
use crate::model::{Clip, Easing, Keyframe};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub enum Preset {
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    Hold,
}

impl Preset {
    fn handles(self) -> Option<Handles> {
        let third = 1.0_f32 / 3.0;
        match self {
            Self::Linear => Some(Handles {
                out_x: third,
                out_y: third,
                in_x: 1.0 - third,
                in_y: 1.0 - third,
            }),
            Self::EaseIn => Some(Handles {
                out_x: 0.42,
                out_y: 0.0,
                in_x: 1.0,
                in_y: 1.0,
            }),
            Self::EaseOut => Some(Handles {
                out_x: 0.0,
                out_y: 0.0,
                in_x: 0.58,
                in_y: 1.0,
            }),
            Self::EaseInOut => Some(Handles {
                out_x: 0.42,
                out_y: 0.0,
                in_x: 0.58,
                in_y: 1.0,
            }),
            Self::Hold => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Handles {
    out_x: f32,
    out_y: f32,
    in_x: f32,
    in_y: f32,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum Ease {
    Named(Preset),
    Custom(Handles),
}

impl Ease {
    fn rewrite(self, keys: &[Keyframe], starts: &[usize]) -> Vec<Keyframe> {
        match self {
            Self::Named(preset) => match preset.handles() {
                Some(handles) => with_curve(keys, starts, handles),
                None => with_hold(keys, starts),
            },
            Self::Custom(handles) => with_curve(keys, starts, handles),
        }
    }
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    ApplyEase {
        clip: Box<Clip>,
        property: String,
        indices: Vec<usize>,
        ease: Ease,
    },
}

pub fn run(request: Request) -> Value {
    match request {
        Request::ApplyEase {
            clip,
            property,
            indices,
            ease,
        } => json!(apply(&clip, &property, &indices, ease)),
    }
}

pub fn apply(clip: &Clip, property: &str, indices: &[usize], ease: Ease) -> Vec<TimelineEdit> {
    let Some(keys) = clip.keyframes.get(property) else {
        return Vec::new();
    };
    let next = ease.rewrite(keys, &segment_starts(keys.len(), indices));
    if next == *keys {
        return Vec::new();
    }
    let mut edited = clip.clone();
    edited.keyframes.insert(property.to_string(), next);
    vec![TimelineEdit::UpdateClip { clip: edited }]
}

fn segment_starts(len: usize, indices: &[usize]) -> Vec<usize> {
    indices
        .iter()
        .copied()
        .filter(|&index| index.saturating_add(1) < len)
        .collect()
}

fn with_curve(keys: &[Keyframe], starts: &[usize], handles: Handles) -> Vec<Keyframe> {
    keys.iter()
        .enumerate()
        .map(|(index, key)| {
            let mut next = key.clone();
            if starts.contains(&index) {
                next.out_x = handles.out_x;
                next.out_y = handles.out_y;
                next.out_easing = Easing::Bezier;
            }
            if index
                .checked_sub(1)
                .is_some_and(|previous| starts.contains(&previous))
            {
                next.in_x = handles.in_x;
                next.in_y = handles.in_y;
            }
            next
        })
        .collect()
}

fn with_hold(keys: &[Keyframe], starts: &[usize]) -> Vec<Keyframe> {
    keys.iter()
        .enumerate()
        .map(|(index, key)| {
            let mut next = key.clone();
            if starts.contains(&index) {
                next.out_easing = Easing::Hold;
            }
            next
        })
        .collect()
}
