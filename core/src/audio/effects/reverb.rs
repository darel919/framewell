use super::effect::Effect;
use crate::audio::dsp::delay_line::DelayLine;
use crate::audio::dsp::mix::dry_wet;
use crate::audio::dsp::sanitize::{clamp_param, flush_denormal};

const COMB_TUNING: [usize; 8] = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
const ALLPASS_TUNING: [usize; 4] = [556, 441, 341, 225];
const STEREO_SPREAD: usize = 23;
const REFERENCE_RATE: f64 = 44_100.0;
const INPUT_GAIN: f64 = 0.015;
const ROOM_FEEDBACK_BASE: f64 = 0.7;
const ROOM_FEEDBACK_SPAN: f64 = 0.28;
const DAMPING: f64 = 0.2;
const ALLPASS_FEEDBACK: f64 = 0.5;

pub struct Reverb {
    channels: [Channel; 2],
    mix: f64,
}

impl Reverb {
    pub fn new(room: f32, mix: f32, sample_rate: f64) -> Self {
        let feedback = ROOM_FEEDBACK_BASE + ROOM_FEEDBACK_SPAN * clamp_param(room, 0.0, 1.0, 0.5);
        Self {
            channels: [
                Channel::new(0, feedback, sample_rate),
                Channel::new(STEREO_SPREAD, feedback, sample_rate),
            ],
            mix: clamp_param(mix, 0.0, 1.0, 0.0),
        }
    }
}

impl Effect for Reverb {
    fn process(&mut self, buf: &mut [f32]) {
        for frame in buf.as_chunks_mut::<2>().0 {
            let input = f64::from(frame[0] + frame[1]) * INPUT_GAIN;
            let wet_left = self.channels[0].tick(input);
            let wet_right = self.channels[1].tick(input);
            frame[0] = dry_wet(frame[0], wet_left, self.mix);
            frame[1] = dry_wet(frame[1], wet_right, self.mix);
        }
    }
}

struct Channel {
    combs: Vec<Comb>,
    allpasses: Vec<Allpass>,
}

impl Channel {
    fn new(spread: usize, feedback: f64, sample_rate: f64) -> Self {
        Self {
            combs: COMB_TUNING
                .iter()
                .map(|&length| Comb::new(scaled(length + spread, sample_rate), feedback))
                .collect(),
            allpasses: ALLPASS_TUNING
                .iter()
                .map(|&length| Allpass::new(scaled(length + spread, sample_rate)))
                .collect(),
        }
    }

    fn tick(&mut self, input: f64) -> f64 {
        let combined: f64 = self.combs.iter_mut().map(|comb| comb.tick(input)).sum();
        self.allpasses
            .iter_mut()
            .fold(combined, |signal, allpass| allpass.tick(signal))
    }
}

fn scaled(length: usize, sample_rate: f64) -> usize {
    (length as f64 * sample_rate / REFERENCE_RATE)
        .round()
        .max(1.0) as usize
}

struct Comb {
    line: DelayLine,
    delay: f64,
    feedback: f64,
    damped: f64,
}

impl Comb {
    fn new(delay: usize, feedback: f64) -> Self {
        Self {
            line: DelayLine::new(delay),
            delay: delay as f64,
            feedback,
            damped: 0.0,
        }
    }

    fn tick(&mut self, input: f64) -> f64 {
        let delayed = self.line.read(self.delay);
        self.damped = flush_denormal(delayed * (1.0 - DAMPING) + self.damped * DAMPING);
        self.line.write(input + self.damped * self.feedback);
        delayed
    }
}

struct Allpass {
    line: DelayLine,
    delay: f64,
}

impl Allpass {
    fn new(delay: usize) -> Self {
        Self {
            line: DelayLine::new(delay),
            delay: delay as f64,
        }
    }

    fn tick(&mut self, input: f64) -> f64 {
        let delayed = self.line.read(self.delay);
        self.line.write(input + delayed * ALLPASS_FEEDBACK);
        delayed - input
    }
}
