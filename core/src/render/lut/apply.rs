use super::{Lut3d, LutDomain};

impl Lut3d {
    pub fn apply(&self, rgb: [f32; 3]) -> [f32; 3] {
        if !self.is_usable() {
            return rgb.map(finite_or_zero);
        }
        let rgb = self.domain.normalise(rgb).map(unit_or_zero);
        let top = self.size - 1;
        let position = rgb.map(|channel| channel * top as f32);
        let low = position.map(|value| (value.floor() as usize).min(top));
        let fraction: [f32; 3] = std::array::from_fn(|axis| position[axis] - low[axis] as f32);
        let mut out = [0.0_f32; 3];
        for corner in 0..8_usize {
            let pick = |axis: usize| (corner >> axis) & 1;
            let index: [usize; 3] = std::array::from_fn(|axis| (low[axis] + pick(axis)).min(top));
            let weight: f32 = (0..3)
                .map(|axis| {
                    if pick(axis) == 1 {
                        fraction[axis]
                    } else {
                        1.0 - fraction[axis]
                    }
                })
                .product();
            for (sum, component) in out.iter_mut().zip(self.sample(index)) {
                *sum += weight * component;
            }
        }
        out
    }

    pub fn apply_look(&self, rgb: [f32; 3]) -> [f32; 3] {
        let bounded = self.domain.bounded(rgb);
        let mapped = self.apply(rgb);
        std::array::from_fn(|axis| mapped[axis] + (finite_or_zero(rgb[axis]) - bounded[axis]))
    }

    pub fn resampled(&self, size: usize, domain: LutDomain) -> Lut3d {
        let step = size.saturating_sub(1).max(1) as f32;
        let mut rgb = Vec::with_capacity(size * size * size * 3);
        for blue in 0..size {
            for green in 0..size {
                for red in 0..size {
                    let node = [red, green, blue].map(|index| index as f32 / step);
                    let input = std::array::from_fn(|axis| {
                        domain.min[axis] + (domain.max[axis] - domain.min[axis]) * node[axis]
                    });
                    rgb.extend(self.apply(input));
                }
            }
        }
        Lut3d { size, rgb, domain }
    }

    fn is_usable(&self) -> bool {
        self.size >= 2
            && self
                .size
                .checked_pow(3)
                .and_then(|entries| entries.checked_mul(3))
                .is_some_and(|expected| expected == self.rgb.len())
            && self.domain.is_valid()
    }

    fn sample(&self, [red, green, blue]: [usize; 3]) -> [f32; 3] {
        let at = ((blue * self.size + green) * self.size + red) * 3;
        [self.rgb[at], self.rgb[at + 1], self.rgb[at + 2]]
    }
}

fn finite_or_zero(value: f32) -> f32 {
    if value.is_finite() { value } else { 0.0 }
}

fn unit_or_zero(value: f32) -> f32 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, 1.0)
    }
}
