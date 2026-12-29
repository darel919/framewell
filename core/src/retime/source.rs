use super::{blend_for_clip, frame_blend};
use crate::model::{Clip, Media, MediaKind, Us};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimedBlend {
    pub lower_us: Us,
    pub upper_us: Us,
    pub weight: f32,
}

pub fn source_blend(clip: &Clip, media: &Media, source_us: Us) -> Option<TimedBlend> {
    if media.kind != MediaKind::Video || !blend_for_clip(clip) {
        return None;
    }
    let rate = media.frame_rate?;
    let last_frame = (rate.frames(media.duration_us) - 1).max(0);
    let blend = frame_blend(source_us, rate, last_frame);
    (blend.lower != blend.upper).then(|| TimedBlend {
        lower_us: rate.time_of(blend.lower),
        upper_us: rate.time_of(blend.upper),
        weight: blend.upper_weight,
    })
}
