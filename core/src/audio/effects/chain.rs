use super::effect::Effect;
use super::registry;
use crate::audio::dsp::sanitize::{clamp_sample_rate, finite_or_zero};
use crate::model::AudioEffect;

pub struct EffectChain {
    effects: Vec<Box<dyn Effect>>,
}

impl EffectChain {
    pub fn new(effects: &[AudioEffect], sample_rate: u32) -> Self {
        let rate = f64::from(clamp_sample_rate(sample_rate));
        Self {
            effects: effects
                .iter()
                .map(|effect| registry::build(effect, rate))
                .collect(),
        }
    }

    pub fn latency_frames(&self) -> usize {
        self.effects.iter().map(|e| e.latency_frames()).sum()
    }

    pub fn process(&mut self, buf: &mut [f32]) {
        sanitize(buf);
        for effect in &mut self.effects {
            effect.process(buf);
        }
        sanitize(buf);
    }
}

fn sanitize(buf: &mut [f32]) {
    for sample in buf.iter_mut() {
        *sample = finite_or_zero(*sample);
    }
}
