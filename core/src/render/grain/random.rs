use std::f64::consts::TAU;

pub const GOLDEN_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;
const TWO_POW_53: f64 = 9_007_199_254_740_992.0;

pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(GOLDEN_GAMMA);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / TWO_POW_53
    }

    pub fn open_unit(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64 + 1.0) / TWO_POW_53
    }

    pub fn normal(&mut self) -> f64 {
        let radius = (-2.0 * self.open_unit().ln()).sqrt();
        radius * (TAU * self.unit()).cos()
    }

    pub fn poisson(&mut self, mean: f64) -> usize {
        let mut arrival = 0.0;
        let mut count = 0;
        loop {
            arrival -= self.open_unit().ln();
            if arrival > mean {
                return count;
            }
            count += 1;
        }
    }
}
