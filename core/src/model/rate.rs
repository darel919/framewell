use super::{Sequence, Us};
use serde::{Deserialize, Serialize};

const MICROS_PER_SECOND: i128 = 1_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawRate")]
pub struct Rate {
    num: u32,
    den: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawRate {
    num: u32,
    den: u32,
}

impl TryFrom<RawRate> for Rate {
    type Error = &'static str;

    fn try_from(raw: RawRate) -> Result<Self, Self::Error> {
        Self::new(raw.num, raw.den).ok_or("frame rate must be positive")
    }
}

impl Rate {
    pub fn new(num: u32, den: u32) -> Option<Self> {
        (num > 0 && den > 0).then_some(Self { num, den })
    }

    pub fn of(sequence: &Sequence) -> Self {
        Self {
            num: sequence.fps_num.max(1),
            den: sequence.fps_den.max(1),
        }
    }

    pub fn parts(self) -> (i64, i64) {
        (i64::from(self.num), i64::from(self.den))
    }

    pub fn same_as(self, other: Rate) -> bool {
        i128::from(self.num) * i128::from(other.den) == i128::from(other.num) * i128::from(self.den)
    }

    pub fn fps(self) -> f64 {
        f64::from(self.num) / f64::from(self.den)
    }

    pub fn timebase(self) -> i64 {
        ((i64::from(self.num) + i64::from(self.den) / 2) / i64::from(self.den)).max(1)
    }

    pub fn frames(self, us: Us) -> i64 {
        let numerator = 2 * i128::from(us.max(0)) * i128::from(self.num)
            + i128::from(self.den) * MICROS_PER_SECOND;
        let denominator = 2 * i128::from(self.den) * MICROS_PER_SECOND;
        i64::try_from(numerator / denominator).unwrap_or(i64::MAX)
    }

    pub fn time_of(self, frame: i64) -> Us {
        let numerator = 2 * i128::from(frame.max(0)) * i128::from(self.den) * MICROS_PER_SECOND
            + i128::from(self.num);
        let denominator = 2 * i128::from(self.num);
        i64::try_from(numerator / denominator).unwrap_or(i64::MAX)
    }

    pub fn snap(self, us: Us) -> Us {
        self.time_of(self.frames(us))
    }

    pub fn speed_for(self, source: Rate) -> f64 {
        let numerator = i128::from(self.num) * i128::from(source.den);
        let denominator = i128::from(self.den) * i128::from(source.num);
        numerator as f64 / denominator as f64
    }
}
