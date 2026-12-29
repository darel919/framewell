use super::Lut3d;

pub const NATIVE_ATLAS_PRECISION: &str = "float32";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tiling {
    pub size: usize,
    pub columns: usize,
    pub rows: usize,
}

impl Tiling {
    pub fn of(size: usize) -> Self {
        let columns = (1..=size.max(1))
            .find(|columns| columns * columns >= size)
            .unwrap_or(1);
        Self {
            size,
            columns,
            rows: size.div_ceil(columns),
        }
    }

    pub fn width(self) -> usize {
        self.columns * self.size
    }

    pub fn height(self) -> usize {
        self.rows * self.size
    }
}

impl Lut3d {
    pub fn tiled_rgb(&self) -> Vec<f32> {
        let tiling = Tiling::of(self.size);
        let width = tiling.width();
        let mut atlas = vec![0.0_f32; width * tiling.height() * 3];
        let texels = atlas.as_chunks_mut::<3>().0;
        let slice = self.size * self.size;
        for (index, rgb) in self.rgb.as_chunks::<3>().0.iter().enumerate() {
            let (blue, green, red) = (
                index / slice,
                (index / self.size) % self.size,
                index % self.size,
            );
            let x = (blue % tiling.columns) * self.size + red;
            let y = (blue / tiling.columns) * self.size + green;
            if let Some(texel) = texels.get_mut(y * width + x) {
                *texel = *rgb;
            }
        }
        atlas
    }
}
