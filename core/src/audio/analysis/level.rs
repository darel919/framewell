use crate::audio::dsp::decibel::gain_to_db;
use crate::audio::dsp::power::mean_square;
use crate::audio::dsp::sanitize::finite_or_zero;

const FULL_SCALE: f32 = 1.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelReading {
    pub peak_dbfs: f32,
    pub rms_dbfs: f32,
    pub clipping: bool,
}

pub fn measure_level(samples: &[f32]) -> LevelReading {
    let peak = samples
        .iter()
        .map(|&sample| finite_or_zero(sample).abs())
        .fold(0.0, f32::max);
    LevelReading {
        peak_dbfs: gain_to_db(f64::from(peak)) as f32,
        rms_dbfs: gain_to_db(mean_square(samples).sqrt()) as f32,
        clipping: peak > FULL_SCALE,
    }
}
