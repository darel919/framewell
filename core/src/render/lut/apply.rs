use super::Lut3d;

impl Lut3d {
    pub fn apply(&self, rgb: [f32; 3]) -> [f32; 3] {
        let rgb = self.domain.normalise(rgb);
        let top = self.size - 1;
        let position = rgb.map(|channel| channel.clamp(0.0, 1.0) * top as f32);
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

    fn sample(&self, [red, green, blue]: [usize; 3]) -> [f32; 3] {
        let at = ((blue * self.size + green) * self.size + red) * 3;
        [self.rgb[at], self.rgb[at + 1], self.rgb[at + 2]]
    }
}
