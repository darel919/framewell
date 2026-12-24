use serde::Serialize;

const WARN_SCORE: f32 = 35.0;
const REDUCE_SCORE: f32 = 60.0;
const PAUSE_SCORE: f32 = 80.0;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum PressureLevel {
    #[default]
    Nominal,
    Warn,
    Reduce,
    Pause,
}

impl PressureLevel {
    pub fn from_score(score: f32) -> Self {
        if score >= PAUSE_SCORE {
            Self::Pause
        } else if score >= REDUCE_SCORE {
            Self::Reduce
        } else if score >= WARN_SCORE {
            Self::Warn
        } else {
            Self::Nominal
        }
    }

    pub fn threshold(self) -> f32 {
        match self {
            Self::Nominal => 0.0,
            Self::Warn => WARN_SCORE,
            Self::Reduce => REDUCE_SCORE,
            Self::Pause => PAUSE_SCORE,
        }
    }

    pub fn preview_scale(self) -> f32 {
        match self {
            Self::Nominal => 1.0,
            Self::Warn => 0.75,
            Self::Reduce => 0.5,
            Self::Pause => 0.25,
        }
    }
}
