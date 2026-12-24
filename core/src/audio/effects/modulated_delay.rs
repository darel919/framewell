use super::effect::Effect;
use crate::audio::dsp::delay_line::DelayLine;
use crate::audio::dsp::mix::dry_wet;
use crate::audio::dsp::sanitize::clamp_param;
use std::f64::consts::TAU;

const MAX_DELAY_MS: f32 = 2_000.0;
const FEEDBACK_LIMIT: f32 = 0.95;
const MIN_RATE_HZ: f32 = 0.01;
const MAX_RATE_HZ: f32 = 10.0;
const DEFAULT_RATE_HZ: f32 = 0.5;
const CHORUS_BASE_MS: f64 = 15.0;
const CHORUS_MAX_DEPTH_MS: f32 = 10.0;
const FLANGER_BASE_MS: f64 = 3.0;
const FLANGER_MAX_DEPTH_MS: f32 = 2.5;

pub struct ModulatedDelay {
    lines: [DelayLine; 2],
    base_delay: f64,
    depth: f64,
    phase: f64,
    phase_step: f64,
    feedback: f64,
    mix: f64,
}

impl ModulatedDelay {
    pub fn delay(time_ms: f32, feedback: f32, mix: f32, sample_rate: f64) -> Self {
        Self::new(
            clamp_param(time_ms, 0.0, MAX_DELAY_MS, 0.0),
            0.0,
            0.0,
            clamp_param(feedback, -FEEDBACK_LIMIT, FEEDBACK_LIMIT, 0.0),
            clamp_param(mix, 0.0, 1.0, 0.0),
            sample_rate,
        )
    }

    pub fn chorus(rate_hz: f32, depth_ms: f32, mix: f32, sample_rate: f64) -> Self {
        Self::new(
            CHORUS_BASE_MS,
            clamp_param(depth_ms, 0.0, CHORUS_MAX_DEPTH_MS, 0.0),
            clamp_param(rate_hz, MIN_RATE_HZ, MAX_RATE_HZ, DEFAULT_RATE_HZ),
            0.0,
            clamp_param(mix, 0.0, 1.0, 0.0),
            sample_rate,
        )
    }

    pub fn flanger(rate_hz: f32, depth_ms: f32, feedback: f32, mix: f32, sample_rate: f64) -> Self {
        Self::new(
            FLANGER_BASE_MS,
            clamp_param(depth_ms, 0.0, FLANGER_MAX_DEPTH_MS, 0.0),
            clamp_param(rate_hz, MIN_RATE_HZ, MAX_RATE_HZ, DEFAULT_RATE_HZ),
            clamp_param(feedback, -FEEDBACK_LIMIT, FEEDBACK_LIMIT, 0.0),
            clamp_param(mix, 0.0, 1.0, 0.0),
            sample_rate,
        )
    }

    fn new(
        base_ms: f64,
        depth_ms: f64,
        rate_hz: f64,
        feedback: f64,
        mix: f64,
        sample_rate: f64,
    ) -> Self {
        let base_delay = base_ms * sample_rate / 1_000.0;
        let depth = depth_ms * sample_rate / 1_000.0;
        let capacity = (base_delay + depth).ceil() as usize + 1;
        Self {
            lines: [DelayLine::new(capacity), DelayLine::new(capacity)],
            base_delay,
            depth,
            phase: 0.0,
            phase_step: rate_hz / sample_rate,
            feedback,
            mix,
        }
    }

    fn tick(&mut self, channel: usize, sample: f32, lfo: f64) -> f32 {
        let delay = self.base_delay + self.depth * lfo;
        let line = &mut self.lines[channel];
        let wet = line.read(delay);
        line.write(f64::from(sample) + wet * self.feedback);
        dry_wet(sample, wet, self.mix)
    }
}

impl Effect for ModulatedDelay {
    fn process(&mut self, buf: &mut [f32]) {
        for frame in buf.as_chunks_mut::<2>().0 {
            let (sin, cos) = (TAU * self.phase).sin_cos();
            self.phase = (self.phase + self.phase_step).fract();
            frame[0] = self.tick(0, frame[0], sin);
            frame[1] = self.tick(1, frame[1], cos);
        }
    }
}
