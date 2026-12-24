use super::effect::Effect;
use crate::audio::dsp::decibel::db_to_gain;
use crate::audio::dsp::delay_line::DelayLine;
use crate::audio::dsp::moving_average::MovingAverage;
use crate::audio::dsp::sanitize::clamp_param;
use crate::audio::dsp::sliding_min::SlidingMin;
use crate::audio::dsp::smoothing::smoothing_coefficient;
use crate::audio::dsp::true_peak::{DETECTION_DELAY, TruePeak};

const CEILING_MIN_DB: f32 = -30.0;
const CEILING_MAX_DB: f32 = 0.0;
const DEFAULT_CEILING_DB: f32 = -1.0;
const MIN_RELEASE_MS: f32 = 1.0;
const MAX_RELEASE_MS: f32 = 1_000.0;
const DEFAULT_RELEASE_MS: f32 = 50.0;
const ATTACK_HALF_WIDTH_MS: f64 = 1.0;

pub struct Limiter {
    detector: TruePeak,
    ceiling: f64,
    minimum: SlidingMin,
    smoothing: MovingAverage,
    lines: [DelayLine; 2],
    latency: usize,
    release: f64,
    gain: f64,
}

impl Limiter {
    pub fn new(ceiling_db: f32, release_ms: f32, sample_rate: f64) -> Self {
        let half_width = (ATTACK_HALF_WIDTH_MS * sample_rate / 1_000.0)
            .round()
            .max(1.0) as usize;
        let window = 2 * half_width + 1;
        let latency = DETECTION_DELAY + 2 * half_width;
        let release_ms = clamp_param(
            release_ms,
            MIN_RELEASE_MS,
            MAX_RELEASE_MS,
            DEFAULT_RELEASE_MS,
        );
        Self {
            detector: TruePeak::new(),
            ceiling: db_to_gain(clamp_param(
                ceiling_db,
                CEILING_MIN_DB,
                CEILING_MAX_DB,
                DEFAULT_CEILING_DB,
            )),
            minimum: SlidingMin::new(window),
            smoothing: MovingAverage::filled(window, 1.0),
            lines: [DelayLine::new(latency), DelayLine::new(latency)],
            latency,
            release: smoothing_coefficient(release_ms, 1_000.0 / sample_rate),
            gain: 1.0,
        }
    }

    fn tick(&mut self, input: [f64; 2]) -> [f64; 2] {
        let peak = self.detector.push(input);
        let required = (self.ceiling / peak).min(1.0);
        let minimum = self.minimum.push(required);
        let target = self.smoothing.push(minimum);
        let delay = self.latency as f64;
        let delayed = [self.lines[0].read(delay), self.lines[1].read(delay)];
        self.lines[0].write(input[0]);
        self.lines[1].write(input[1]);
        self.gain = self.follow(target);
        delayed.map(|sample| sample * self.gain)
    }

    fn follow(&self, target: f64) -> f64 {
        if target < self.gain {
            target
        } else {
            self.release * self.gain + (1.0 - self.release) * target
        }
    }
}

impl Effect for Limiter {
    fn latency_frames(&self) -> usize {
        self.latency
    }

    fn process(&mut self, buf: &mut [f32]) {
        for frame in buf.as_chunks_mut::<2>().0 {
            let output = self.tick([f64::from(frame[0]), f64::from(frame[1])]);
            frame[0] = output[0] as f32;
            frame[1] = output[1] as f32;
        }
    }
}
