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
    speed_curve(clip).source_span(offset_us)
}

pub fn speed_at(clip: &Clip, offset_us: Us) -> f32 {
    speed_curve(clip).speed_at(offset_us)
}

pub fn blend_for_clip(clip: &Clip) -> bool {
    let curve = speed_curve(clip);
    blend_wanted(clip.smooth_retime, curve.slowest(), curve.is_ramping())
}
