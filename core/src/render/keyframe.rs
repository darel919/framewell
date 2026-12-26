use crate::model::{Easing, Keyframe};

const BISECTION_STEPS: u32 = 32;

pub fn keyframe_value(keys: &[Keyframe], time_us: i64, default: f32) -> f32 {
    let (Some(first), Some(last)) = (keys.first(), keys.last()) else {
        return default;
    };
    if time_us <= first.time_us {
        return first.value;
    }
    if time_us >= last.time_us {
        return last.value;
    }
    keys.windows(2)
        .find(|pair| time_us < pair[1].time_us)
        .map_or(last.value, |pair| {
            segment_value(&pair[0], &pair[1], time_us)
        })
}

fn segment_value(left: &Keyframe, right: &Keyframe, time_us: i64) -> f32 {
    if left.out_easing == Easing::Hold {
        return left.value;
    }
    let span = right.time_us as f64 - left.time_us as f64;
    if span <= 0.0 {
        return right.value;
    }
    let elapsed = time_us as f64 - left.time_us as f64;
    let fraction = (elapsed / span).clamp(0.0, 1.0) as f32;
    left.value + (right.value - left.value) * ease(left, right, fraction)
}

fn ease(left: &Keyframe, right: &Keyframe, fraction: f32) -> f32 {
    let x1 = finite_or_zero(left.out_x).clamp(0.0, 1.0);
    let x2 = finite_or_zero(right.in_x).clamp(0.0, 1.0);
    let parameter = solve_parameter(x1, x2, fraction);
    bezier(
        finite_or_zero(left.out_y),
        finite_or_zero(right.in_y),
        parameter,
    )
}

pub(super) fn solve_parameter(x1: f32, x2: f32, fraction: f32) -> f32 {
    let mut low = 0.0_f32;
    let mut high = 1.0_f32;
    for _ in 0..BISECTION_STEPS {
        let mid = 0.5 * (low + high);
        if bezier(x1, x2, mid) < fraction {
            low = mid;
        } else {
            high = mid;
        }
    }
    0.5 * (low + high)
}

fn bezier(p1: f32, p2: f32, t: f32) -> f32 {
    let inverse = 1.0 - t;
    3.0 * inverse * inverse * t * p1 + 3.0 * inverse * t * t * p2 + t * t * t
}

fn finite_or_zero(value: f32) -> f32 {
    if value.is_finite() { value } else { 0.0 }
}
