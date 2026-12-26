use super::{SpeedCurve, blend_wanted};
use crate::model::{Clip, Us};

pub fn is_keyed(clip: &Clip) -> bool {
    !clip.speed_keys.is_empty()
}

pub fn speed_curve(clip: &Clip) -> SpeedCurve {
    SpeedCurve {
        keys: clip.speed_keys.clone(),
        default_speed: clip.speed,
    }
}

pub fn source_span(clip: &Clip, offset_us: Us) -> Us {
    if !is_keyed(clip) {
        return (offset_us as f64 * f64::from(clip.speed)).floor() as Us;
    }
    let curve = speed_curve(clip);
    if offset_us < 0 {
        -curve.source_at(-offset_us)
    } else {
        curve.source_at(offset_us)
    }
}

pub fn speed_at(clip: &Clip, offset_us: Us) -> f32 {
    speed_curve(clip).speed_at(offset_us)
}

pub fn blend_for_clip(clip: &Clip) -> bool {
    let curve = speed_curve(clip);
    blend_wanted(clip.smooth_retime, curve.slowest(), curve.is_ramping())
}
