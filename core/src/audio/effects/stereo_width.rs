use super::effect::Effect;
use crate::audio::dsp::sanitize::clamp_param;

const MAX_WIDTH: f32 = 2.0;
const DEFAULT_WIDTH: f32 = 1.0;

pub struct StereoWidth {
    width: f64,
}

impl StereoWidth {
    pub fn new(width: f32) -> Self {
        Self {
            width: clamp_param(width, 0.0, MAX_WIDTH, DEFAULT_WIDTH),
        }
    }
}

impl Effect for StereoWidth {
    fn process(&mut self, buf: &mut [f32]) {
        for frame in buf.as_chunks_mut::<2>().0 {
            let (left, right) = (f64::from(frame[0]), f64::from(frame[1]));
            let mid = (left + right) * 0.5;
            let side = (left - right) * 0.5 * self.width;
            frame[0] = (mid + side) as f32;
            frame[1] = (mid - side) as f32;
        }
    }
}
