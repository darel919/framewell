use super::{AtlasUnavailable, Lut3d};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Volume {
    pub edge: usize,
}

impl Volume {
    pub fn of(lut: &Lut3d) -> Self {
        Self { edge: lut.size }
    }

    pub fn extent(self) -> [usize; 3] {
        [self.edge; 3]
    }

    pub fn texel_index(self, [red, green, blue]: [usize; 3]) -> usize {
        red + self.edge * (green + self.edge * blue)
    }

    pub fn texels(self, lut: &Lut3d) -> Vec<f32> {
        let edge = self.edge;
        let mut texels = vec![0.0_f32; edge * edge * edge * 3];
        for (entry, rgb) in lut.rgb.as_chunks::<3>().0.iter().enumerate() {
            let (blue, green, red) = (entry / (edge * edge), (entry / edge) % edge, entry % edge);
            let at = self.texel_index([red, green, blue]) * 3;
            if let Some(texel) = texels.get_mut(at..at + 3) {
                texel.copy_from_slice(rgb);
            }
        }
        texels
    }

    pub fn require_limit(self, limit: usize) -> Result<(), AtlasUnavailable> {
        if limit == 0 {
            return Err(AtlasUnavailable::NoTextureLimit);
        }
        if self.edge > limit {
            return Err(AtlasUnavailable::VolumeTooLarge {
                edge: self.edge,
                limit,
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::LutDomain;

    const DOMAIN: LutDomain = LutDomain {
        min: [-0.5, 0.0, 0.25],
        max: [1.5, 1.0, 0.75],
    };
    const SAMPLES: [f32; 9] = [-0.2, 0.0, 0.1, 0.37, 0.5, 0.81, 1.0, 1.3, 1.9];

    fn asymmetric(edge: usize) -> Lut3d {
        let top = (edge - 1) as f32;
        let rgb = (0..edge * edge * edge)
            .flat_map(|entry| {
                let (blue, green, red) =
                    (entry / (edge * edge), (entry / edge) % edge, entry % edge);
                let [r, g, b] = [red, green, blue].map(|index| index as f32 / top);
                [
                    0.9 * r + 0.05 * b,
                    1.0 - 0.7 * g - 0.1 * r,
                    0.8 * b + 0.15 * g,
                ]
            })
            .collect();
        Lut3d {
            size: edge,
            rgb,
            domain: DOMAIN,
        }
    }

    fn texture_offset(edge: usize, [x, y, z]: [usize; 3]) -> usize {
        x + edge * (y + edge * z)
    }

    fn fetch(edge: usize, texels: &[f32], texel: [i32; 3]) -> [f32; 3] {
        let top = edge - 1;
        let texel = texel.map(|index| (index.max(0) as usize).min(top));
        let at = texture_offset(edge, texel) * 3;
        [texels[at], texels[at + 1], texels[at + 2]]
    }

    fn sample_like_shader(edge: usize, texels: &[f32], signal: [f32; 3]) -> [f32; 3] {
        let top = (edge - 1) as f32;
        let position: [f32; 3] = std::array::from_fn(|axis| {
            let span = DOMAIN.max[axis] - DOMAIN.min[axis];
            ((signal[axis] - DOMAIN.min[axis]) / span).clamp(0.0, 1.0) * top
        });
        let base = position.map(|value| value.floor() as i32);
        let fraction: [f32; 3] = std::array::from_fn(|axis| position[axis] - base[axis] as f32);
        let mut out = [0.0_f32; 3];
        for corner in 0..8_usize {
            let pick = |axis: usize| (corner >> axis) & 1;
            let texel = std::array::from_fn(|axis| base[axis] + pick(axis) as i32);
            let weight: f32 = (0..3)
                .map(|axis| {
                    if pick(axis) == 1 {
                        fraction[axis]
                    } else {
                        1.0 - fraction[axis]
                    }
                })
                .product();
            for (sum, component) in out.iter_mut().zip(fetch(edge, texels, texel)) {
                *sum += weight * component;
            }
        }
        out
    }

    #[test]
    fn sampling_the_texel_layout_matches_the_cpu_reference() {
        for edge in [17, 33, 65] {
            let lut = asymmetric(edge);
            let volume = Volume::of(&lut);
            let texels = volume.texels(&lut);
            for red in SAMPLES {
                for green in SAMPLES {
                    for blue in SAMPLES {
                        let signal = [red, green, blue];
                        let expected = lut.apply(signal);
                        let actual = sample_like_shader(edge, &texels, signal);
                        assert!(
                            expected
                                .iter()
                                .zip(actual)
                                .all(|(want, got)| (want - got).abs() <= 1e-5),
                            "edge {edge} signal {signal:?}: expected {expected:?}, sampled {actual:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_volume_wider_than_the_device_edge_is_reported_with_both_sizes() {
        let volume = Volume { edge: 65 };
        assert_eq!(volume.require_limit(256), Ok(()));
        assert_eq!(
            volume.require_limit(32),
            Err(AtlasUnavailable::VolumeTooLarge {
                edge: 65,
                limit: 32
            })
        );
        assert_eq!(
            volume.require_limit(0),
            Err(AtlasUnavailable::NoTextureLimit)
        );
    }
}
