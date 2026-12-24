use super::effect::Effect;
use crate::audio::dsp::biquad::StereoBiquad;
use crate::audio::dsp::cookbook;
use crate::audio::dsp::sanitize::clamp_param;

const GAIN_LIMIT_DB: f32 = 24.0;
const LOW_SHELF_HZ: f64 = 200.0;
const MID_PEAK_HZ: f64 = 1_000.0;
const MID_PEAK_Q: f64 = 1.0;
const HIGH_SHELF_HZ: f64 = 5_000.0;

pub struct Equalizer {
    bands: [StereoBiquad; 3],
}

impl Equalizer {
    pub fn new(low_db: f32, mid_db: f32, high_db: f32, sample_rate: f64) -> Self {
        let gain = |db: f32| clamp_param(db, -GAIN_LIMIT_DB, GAIN_LIMIT_DB, 0.0);
        Self {
            bands: [
                StereoBiquad::new(cookbook::low_shelf(LOW_SHELF_HZ, gain(low_db), sample_rate)),
                StereoBiquad::new(cookbook::peaking(
                    MID_PEAK_HZ,
                    gain(mid_db),
                    MID_PEAK_Q,
                    sample_rate,
                )),
                StereoBiquad::new(cookbook::high_shelf(
                    HIGH_SHELF_HZ,
                    gain(high_db),
                    sample_rate,
                )),
            ],
        }
    }
}

impl Effect for Equalizer {
    fn process(&mut self, buf: &mut [f32]) {
        for band in &mut self.bands {
            band.process(buf);
        }
    }
}
