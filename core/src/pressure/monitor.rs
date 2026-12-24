use serde::Serialize;

use super::input::PressureInput;
use super::level::PressureLevel;
use super::score::{forced_pause, minutes_to_failure, pressure_score};

const HYSTERESIS_POINTS: f32 = 10.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pressure {
    pub score: f32,
    pub level: PressureLevel,
    pub minutes_to_failure: Option<f32>,
    pub preview_scale: f32,
}

#[derive(Debug, Default)]
pub struct PressureMonitor {
    level: PressureLevel,
}

impl PressureMonitor {
    pub fn update(&mut self, input: PressureInput) -> Pressure {
        let score = pressure_score(&input);
        let target = if forced_pause(&input) {
            PressureLevel::Pause
        } else {
            PressureLevel::from_score(score)
        };
        self.level = settle(self.level, target, score);
        Pressure {
            score,
            level: self.level,
            minutes_to_failure: minutes_to_failure(&input),
            preview_scale: self.level.preview_scale(),
        }
    }
}

fn settle(current: PressureLevel, target: PressureLevel, score: f32) -> PressureLevel {
    if target >= current || score < current.threshold() - HYSTERESIS_POINTS {
        target
    } else {
        current
    }
}
