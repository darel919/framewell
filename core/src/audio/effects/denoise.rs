use super::effect::Effect;
use super::noise_gate::NoiseGate;
use crate::audio::dsp::biquad::StereoBiquad;
use crate::audio::dsp::cookbook::{self, MAX_FREQUENCY_FRACTION};
use std::f64::consts::FRAC_1_SQRT_2;

const HARMONIC_COUNT: u32 = 8;
const NOTCH_Q: f64 = 10.0;

pub struct Denoise {
    filters: Vec<StereoBiquad>,
    gate: NoiseGate,
}

impl Denoise {
    pub fn new(tonal_hz: f32, rumble_cutoff_hz: f32, broadband: f32, sample_rate: f64) -> Self {
        let mut filters = Vec::new();
        if let Some(cutoff) = positive_frequency(rumble_cutoff_hz, sample_rate) {
            filters.push(StereoBiquad::new(cookbook::high_pass(
                cutoff,
                FRAC_1_SQRT_2,
                sample_rate,
            )));
        }
        if let Some(fundamental) = positive_frequency(tonal_hz, sample_rate) {
            filters.extend(
                harmonics(fundamental, sample_rate)
                    .map(|freq| StereoBiquad::new(cookbook::notch(freq, NOTCH_Q, sample_rate))),
            );
        }
        Self {
            filters,
            gate: NoiseGate::new(broadband, sample_rate),
        }
    }
}

impl Effect for Denoise {
    fn process(&mut self, buf: &mut [f32]) {
        for filter in &mut self.filters {
            filter.process(buf);
        }
        self.gate.process(buf);
    }
}

fn positive_frequency(hz: f32, sample_rate: f64) -> Option<f64> {
    let freq = f64::from(hz);
    (hz.is_finite() && freq > 0.0 && freq < MAX_FREQUENCY_FRACTION * sample_rate).then_some(freq)
}

fn harmonics(fundamental: f64, sample_rate: f64) -> impl Iterator<Item = f64> {
    let limit = MAX_FREQUENCY_FRACTION * sample_rate;
    (1..=HARMONIC_COUNT)
        .map(move |order| fundamental * f64::from(order))
        .take_while(move |&freq| freq < limit)
}
