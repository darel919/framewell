use super::effect::Effect;
use crate::audio::dsp::mix::dry_wet;
use crate::audio::dsp::sanitize::clamp_param;

const MAX_EXTRA_GAIN: f64 = 19.0;

pub struct Distortion {
    drive: f64,
    gain: f64,
    normalizer: f64,
    mix: f64,
}

impl Distortion {
    pub fn new(drive: f32, mix: f32) -> Self {
        let drive = clamp_param(drive, 0.0, 1.0, 0.0);
        let gain = 1.0 + MAX_EXTRA_GAIN * drive;
        Self {
            drive,
            gain,
            normalizer: 1.0 / gain.tanh(),
            mix: clamp_param(mix, 0.0, 1.0, 0.0),
        }
    }

    fn shape(&self, x: f64) -> f64 {
        let saturated = (self.gain * x).tanh() * self.normalizer;
        x + self.drive * (saturated - x)
    }
}

impl Effect for Distortion {
    fn process(&mut self, buf: &mut [f32]) {
        for sample in buf.iter_mut() {
            let shaped = self.shape(f64::from(*sample));
            *sample = dry_wet(*sample, shaped, self.mix);
        }
    }
}
