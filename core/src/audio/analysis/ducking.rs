use crate::audio::dsp::decibel::db_to_gain;
use crate::audio::dsp::sanitize::clamp_param;
use crate::audio::dsp::smoothing::smoothing_coefficient;
use crate::model::Ducking;

const THRESHOLD_MIN_DB: f32 = -120.0;
const THRESHOLD_MAX_DB: f32 = 0.0;
const AMOUNT_LIMIT_DB: f32 = 60.0;
const TIME_LIMIT_MS: f32 = 10_000.0;

pub fn ducking_gain(source_db: &[f32], window_ms: u32, ducking: &Ducking) -> Vec<f32> {
    let ducker = Ducker::new(ducking, f64::from(window_ms.max(1)));
    source_db
        .iter()
        .scan(1.0, |gain, &level| {
            *gain = ducker.step(*gain, f64::from(level));
            Some(*gain as f32)
        })
        .collect()
}

struct Ducker {
    threshold_db: f64,
    reduced_gain: f64,
    attack: f64,
    release: f64,
}

impl Ducker {
    fn new(ducking: &Ducking, window_ms: f64) -> Self {
        let defaults = Ducking::default();
        let amount_db = clamp_param(
            ducking.amount_db,
            -AMOUNT_LIMIT_DB,
            AMOUNT_LIMIT_DB,
            defaults.amount_db,
        );
        let attack_ms = clamp_param(ducking.attack_ms, 0.0, TIME_LIMIT_MS, defaults.attack_ms);
        let release_ms = clamp_param(ducking.release_ms, 0.0, TIME_LIMIT_MS, defaults.release_ms);
        Self {
            threshold_db: clamp_param(
                ducking.threshold_db,
                THRESHOLD_MIN_DB,
                THRESHOLD_MAX_DB,
                defaults.threshold_db,
            ),
            reduced_gain: db_to_gain(-amount_db.abs()),
            attack: smoothing_coefficient(attack_ms, window_ms),
            release: smoothing_coefficient(release_ms, window_ms),
        }
    }

    fn step(&self, gain: f64, level_db: f64) -> f64 {
        let target = if level_db >= self.threshold_db {
            self.reduced_gain
        } else {
            1.0
        };
        let coefficient = if target < gain {
            self.attack
        } else {
            self.release
        };
        coefficient * gain + (1.0 - coefficient) * target
    }
}
