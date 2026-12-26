pub(super) const STEP: i64 = 1024;

pub(in crate::audio::mixdown) type Integral = Box<dyn Fn(i64) -> f64 + Send>;

pub(super) struct SourceMap {
    integral: Integral,
    block: i64,
    low: f64,
    high: f64,
}

impl SourceMap {
    pub(super) fn new(integral: Integral) -> Self {
        Self {
            integral,
            block: i64::MIN,
            low: 0.0,
            high: 0.0,
        }
    }

    pub(super) fn at(&mut self, frame: i64) -> f64 {
        let block = frame.div_euclid(STEP);
        if block != self.block {
            self.low = (self.integral)(block * STEP);
            self.high = (self.integral)((block + 1) * STEP);
            self.block = block;
        }
        let along = (frame - block * STEP) as f64 / STEP as f64;
        self.low + (self.high - self.low) * along
    }
}
