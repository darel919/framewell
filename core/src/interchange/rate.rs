use crate::model::Project;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rate {
    num: i64,
    den: i64,
}

impl Rate {
    pub fn of(project: &Project) -> Self {
        Self {
            num: i64::from(project.fps_num.max(1)),
            den: i64::from(project.fps_den.max(1)),
        }
    }

    pub fn parts(self) -> (i64, i64) {
        (self.num, self.den)
    }

    pub fn fps(self) -> f64 {
        self.num as f64 / self.den as f64
    }

    pub fn timebase(self) -> i64 {
        ((self.num + self.den / 2) / self.den).max(1)
    }

    pub fn frames(self, us: i64) -> i64 {
        let numerator = i128::from(us.max(0)) * i128::from(self.num);
        let denominator = i128::from(self.den) * 1_000_000;
        i64::try_from((numerator + denominator / 2) / denominator).unwrap_or(i64::MAX)
    }
}
