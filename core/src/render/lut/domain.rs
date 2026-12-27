#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LutDomain {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

impl LutDomain {
    pub(crate) fn bounded(self, rgb: [f32; 3]) -> [f32; 3] {
        std::array::from_fn(|axis| rgb[axis].max(self.min[axis]).min(self.max[axis]))
    }

    pub const UNIT: Self = Self {
        min: [0.0; 3],
        max: [1.0; 3],
    };

    pub fn normalise(self, rgb: [f32; 3]) -> [f32; 3] {
        std::array::from_fn(|channel| {
            (rgb[channel] - self.min[channel]) / (self.max[channel] - self.min[channel])
        })
    }

    pub fn is_valid(self) -> bool {
        (0..3).all(|channel| {
            self.min[channel].is_finite()
                && self.max[channel].is_finite()
                && self.min[channel] < self.max[channel]
                && (self.max[channel] - self.min[channel]).is_finite()
        })
    }
}
