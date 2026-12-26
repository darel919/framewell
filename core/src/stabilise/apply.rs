use super::analysis::{Analysis, Correction};
use crate::compositor::motion::sampled_transform;
use crate::edit::TimelineEdit;
use crate::model::{Clip, Easing, Keyframe, Stabilisation, Transform, Us};
use crate::render::transform::{Canvas, source_to_output};
use std::collections::{BTreeMap, BTreeSet};

const STABILISED: [&str; 3] = ["x", "y", "scale"];
const TIMED: [&str; 4] = ["x", "y", "scale", "rotation"];
const LINEAR_OUT: f32 = 1.0 / 3.0;
const LINEAR_IN: f32 = 2.0 / 3.0;
const CENTRE: [f32; 2] = [0.5, 0.5];

pub fn apply(clip: &Clip, analysis: &Analysis, output_aspect: f32) -> Vec<TimelineEdit> {
    let base = restored(clip);
    let canvas = Canvas {
        input_aspect: analysis.input_aspect,
        output_aspect,
    };
    let placed = placed_keys(&base, analysis, canvas);
    let previous = previous_keys(&base);
    let mut edited = base;
    edited
        .keyframes
        .insert("x".into(), keyframes(&placed, |t| t.x));
    edited
        .keyframes
        .insert("y".into(), keyframes(&placed, |t| t.y));
    edited
        .keyframes
        .insert("scale".into(), keyframes(&placed, |t| t.scale));
    edited.stabilisation = Some(Stabilisation { previous });
    vec![TimelineEdit::UpdateClip { clip: edited }]
}

fn placed_keys(base: &Clip, analysis: &Analysis, canvas: Canvas) -> Vec<(Us, Transform)> {
    key_times(base, &analysis.corrections)
        .into_iter()
        .map(|time_us| (time_us, placed_transform(base, analysis, canvas, time_us)))
        .collect()
}

pub fn remove(clip: &Clip) -> Vec<TimelineEdit> {
    if clip.stabilisation.is_none() {
        return Vec::new();
    }
    vec![TimelineEdit::UpdateClip {
        clip: restored(clip),
    }]
}

fn restored(clip: &Clip) -> Clip {
    let Some(record) = &clip.stabilisation else {
        return clip.clone();
    };
    let mut restored = clip.clone();
    for key in STABILISED {
        match record.previous.get(key) {
            Some(keys) => {
                restored.keyframes.insert(key.to_owned(), keys.clone());
            }
            None => {
                restored.keyframes.remove(key);
            }
        }
    }
    restored.stabilisation = None;
    restored
}

fn placed_transform(base: &Clip, analysis: &Analysis, canvas: Canvas, time_us: Us) -> Transform {
    let mut transform = sampled_transform(base, time_us);
    transform.scale *= analysis.zoom;
    let [dx, dy] = output_shift(&analysis.corrections, time_us, canvas, &transform);
    transform.x += dx / canvas.output_aspect;
    transform.y += dy;
    transform
}

fn output_shift(
    corrections: &[Correction],
    time_us: Us,
    canvas: Canvas,
    transform: &Transform,
) -> [f32; 2] {
    let [uv_x, uv_y] = correction_at(corrections, time_us);
    let frame = Transform {
        scale: transform.scale,
        rotation: transform.rotation,
        ..Transform::default()
    };
    let origin = source_to_output(CENTRE, &frame, canvas);
    let moved = source_to_output([CENTRE[0] + uv_x, CENTRE[1] + uv_y], &frame, canvas);
    [moved[0] - origin[0], moved[1] - origin[1]]
}

fn correction_at(corrections: &[Correction], time_us: Us) -> [f32; 2] {
    let after = corrections.partition_point(|sample| sample.time_us <= time_us);
    match (
        after
            .checked_sub(1)
            .and_then(|index| corrections.get(index)),
        corrections.get(after),
    ) {
        (Some(left), Some(right)) => interpolate(left, right, time_us),
        (Some(edge), None) | (None, Some(edge)) => [edge.x, edge.y],
        (None, None) => [0.0; 2],
    }
}

fn interpolate(left: &Correction, right: &Correction, time_us: Us) -> [f32; 2] {
    let span = (right.time_us - left.time_us) as f32;
    let fraction = if span > 0.0 {
        (time_us - left.time_us) as f32 / span
    } else {
        0.0
    };
    [
        left.x + (right.x - left.x) * fraction,
        left.y + (right.y - left.y) * fraction,
    ]
}

fn key_times(base: &Clip, corrections: &[Correction]) -> Vec<Us> {
    let keyed = TIMED
        .iter()
        .filter_map(|key| base.keyframes.get(*key))
        .flatten()
        .map(|key| key.time_us);
    let times: BTreeSet<Us> = corrections
        .iter()
        .map(|sample| sample.time_us)
        .chain(keyed)
        .collect();
    times.into_iter().collect()
}

fn keyframes(placed: &[(Us, Transform)], value_of: impl Fn(&Transform) -> f32) -> Vec<Keyframe> {
    placed
        .iter()
        .map(|(time_us, transform)| Keyframe {
            time_us: *time_us,
            value: value_of(transform),
            out_x: LINEAR_OUT,
            out_y: LINEAR_OUT,
            in_x: LINEAR_IN,
            in_y: LINEAR_IN,
            out_easing: Easing::Bezier,
        })
        .collect()
}

fn previous_keys(base: &Clip) -> BTreeMap<String, Vec<Keyframe>> {
    STABILISED
        .iter()
        .filter_map(|key| {
            base.keyframes
                .get(*key)
                .map(|keys| ((*key).to_owned(), keys.clone()))
        })
        .collect()
}
