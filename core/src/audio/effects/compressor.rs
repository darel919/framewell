use super::effect::Effect;
use crate::audio::dsp::decibel::{db_to_gain, gain_to_db};
use crate::audio::dsp::sanitize::{clamp_param, flush_denormal};
use crate::audio::dsp::smoothing::smoothing_coefficient;

const THRESHOLD_MIN_DB: f32 = -60.0;
const THRESHOLD_MAX_DB: f32 = 0.0;
const MAX_RATIO: f32 = 20.0;
const MAKEUP_LIMIT_DB: f32 = 24.0;
const MIN_ATTACK_MS: f32 = 0.1;
const MAX_ATTACK_MS: f32 = 500.0;
const MIN_RELEASE_MS: f32 = 1.0;
const MAX_RELEASE_MS: f32 = 5_000.0;

pub struct Compressor {
    threshold_db: f64,
    reduction_slope: f64,
    makeup_db: f64,
    attack: f64,
    release: f64,
    envelope: f64,
}

impl Compressor {
    pub fn new(
        threshold_db: f32,
        ratio: f32,
        attack_ms: f32,
        release_ms: f32,
        makeup_db: f32,
        sample_rate: f64,
    ) -> Self {
        let ratio = clamp_param(ratio, 1.0, MAX_RATIO, 1.0);
        let step_ms = 1_000.0 / sample_rate;
        let attack_ms = clamp_param(attack_ms, MIN_ATTACK_MS, MAX_ATTACK_MS, 10.0);
        let release_ms = clamp_param(release_ms, MIN_RELEASE_MS, MAX_RELEASE_MS, 100.0);
        Self {
            threshold_db: clamp_param(threshold_db, THRESHOLD_MIN_DB, THRESHOLD_MAX_DB, -20.0),
            reduction_slope: 1.0 - 1.0 / ratio,
            makeup_db: clamp_param(makeup_db, -MAKEUP_LIMIT_DB, MAKEUP_LIMIT_DB, 0.0),
            attack: smoothing_coefficient(attack_ms, step_ms),
            release: smoothing_coefficient(release_ms, step_ms),
            envelope: 0.0,
        }
    }

    fn gain_for(&mut self, level: f64) -> f64 {
        let coefficient = if level > self.envelope {
            self.attack
        } else {
            self.release
        };
        self.envelope = flush_denormal(coefficient * self.envelope + (1.0 - coefficient) * level);
        let overshoot_db = gain_to_db(self.envelope) - self.threshold_db;
        let reduction_db = overshoot_db.max(0.0) * self.reduction_slope;
        db_to_gain(self.makeup_db - reduction_db)
    }
}

impl Effect for Compressor {
    fn process(&mut self, buf: &mut [f32]) {
        for frame in buf.as_chunks_mut::<2>().0 {
            let level = f64::from(frame[0].abs().max(frame[1].abs()));
            let gain = self.gain_for(level) as f32;
            frame[0] *= gain;
            frame[1] *= gain;
        }
    }
}
