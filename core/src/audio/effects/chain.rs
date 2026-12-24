use super::compressor::Compressor;
use super::denoise::Denoise;
use super::distortion::Distortion;
use super::effect::Effect;
use super::equalizer::Equalizer;
use super::limiter::Limiter;
use super::modulated_delay::ModulatedDelay;
use super::reverb::Reverb;
use super::stereo_width::StereoWidth;
use crate::audio::dsp::sanitize::{clamp_sample_rate, finite_or_zero};
use crate::model::AudioEffect;

pub struct EffectChain {
    effects: Vec<Box<dyn Effect>>,
}

impl EffectChain {
    pub fn new(effects: &[AudioEffect], sample_rate: u32) -> Self {
        let rate = f64::from(clamp_sample_rate(sample_rate));
        Self {
            effects: effects.iter().map(|effect| build(effect, rate)).collect(),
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

fn build(effect: &AudioEffect, sample_rate: f64) -> Box<dyn Effect> {
    match *effect {
        AudioEffect::Eq {
            low_db,
            mid_db,
            high_db,
        } => Box::new(Equalizer::new(low_db, mid_db, high_db, sample_rate)),
        AudioEffect::Compressor {
            threshold_db,
            ratio,
            attack_ms,
            release_ms,
            makeup_db,
        } => Box::new(Compressor::new(
            threshold_db,
            ratio,
            attack_ms,
            release_ms,
            makeup_db,
            sample_rate,
        )),
        AudioEffect::Reverb { room, mix } => Box::new(Reverb::new(room, mix, sample_rate)),
        AudioEffect::Delay {
            time_ms,
            feedback,
            mix,
        } => Box::new(ModulatedDelay::delay(time_ms, feedback, mix, sample_rate)),
        AudioEffect::Chorus {
            rate_hz,
            depth_ms,
            mix,
        } => Box::new(ModulatedDelay::chorus(rate_hz, depth_ms, mix, sample_rate)),
        AudioEffect::Flanger {
            rate_hz,
            depth_ms,
            feedback,
            mix,
        } => Box::new(ModulatedDelay::flanger(
            rate_hz,
            depth_ms,
            feedback,
            mix,
            sample_rate,
        )),
        AudioEffect::Distortion { drive, mix } => Box::new(Distortion::new(drive, mix)),
        AudioEffect::Denoise {
            tonal_hz,
            rumble_cutoff_hz,
        } => Box::new(Denoise::new(tonal_hz, rumble_cutoff_hz, sample_rate)),
        AudioEffect::Limiter {
            ceiling_db,
            release_ms,
        } => Box::new(Limiter::new(ceiling_db, release_ms, sample_rate)),
        AudioEffect::StereoWidth { width } => Box::new(StereoWidth::new(width)),
    }
}
