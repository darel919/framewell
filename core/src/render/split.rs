use super::keyframe::{keyframe_value, solve_parameter};
use crate::model::{Easing, Keyframe};

type Point = (f32, f32);

pub fn split_keys(keys: &[Keyframe], at_us: i64) -> (Vec<Keyframe>, Vec<Keyframe>) {
    if keys.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let mut early: Vec<Keyframe> = keys.iter().filter(|k| k.time_us < at_us).cloned().collect();
    let mut late: Vec<Keyframe> = keys.iter().filter(|k| k.time_us > at_us).cloned().collect();
    let mut boundary = keys
        .iter()
        .find(|k| k.time_us == at_us)
        .cloned()
        .unwrap_or_else(|| Keyframe {
            time_us: at_us,
            value: keyframe_value(keys, at_us, 0.0),
            ..Keyframe::default()
        });
    let mut start = boundary.clone();
    if let (Some(left), Some(right)) = (early.last_mut(), late.first_mut())
        && keys.iter().all(|k| k.time_us != at_us)
    {
        divide_segment(left, right, &mut boundary, &mut start);
    }
    early.push(boundary);
    late.insert(0, start);
    for key in &mut late {
        key.time_us -= at_us;
    }
    (early, late)
}

fn divide_segment(
    left: &mut Keyframe,
    right: &mut Keyframe,
    end: &mut Keyframe,
    start: &mut Keyframe,
) {
    start.out_easing = left.out_easing;
    if left.out_easing == Easing::Hold {
        return;
    }
    let span = (right.time_us - left.time_us) as f32;
    let fraction = (end.time_us - left.time_us) as f32 / span;
    let p1 = (left.out_x.clamp(0.0, 1.0), left.out_y);
    let p2 = (right.in_x.clamp(0.0, 1.0), right.in_y);
    let s = solve_parameter(p1.0, p2.0, fraction);
    let a = lerp((0.0, 0.0), p1, s);
    let b = lerp(p1, p2, s);
    let c = lerp(p2, (1.0, 1.0), s);
    let d = lerp(a, b, s);
    let e = lerp(b, c, s);
    let mid = lerp(d, e, s);
    (left.out_x, left.out_y) = within(a, (0.0, 0.0), mid);
    (end.in_x, end.in_y) = within(d, (0.0, 0.0), mid);
    (start.out_x, start.out_y) = within(e, mid, (1.0, 1.0));
    (right.in_x, right.in_y) = within(c, mid, (1.0, 1.0));
}

fn lerp(from: Point, to: Point, t: f32) -> Point {
    (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t)
}

fn within(point: Point, low: Point, high: Point) -> Point {
    let scale = |value: f32, from: f32, to: f32| {
        if (to - from).abs() < 1e-6 {
            0.0
        } else {
            (value - from) / (to - from)
        }
    };
    (scale(point.0, low.0, high.0), scale(point.1, low.1, high.1))
}
