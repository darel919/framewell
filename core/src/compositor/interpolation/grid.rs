#[derive(Debug, Clone, PartialEq)]
pub struct Grid<const N: usize> {
    width: usize,
    height: usize,
    data: Vec<[f32; N]>,
}

impl<const N: usize> Grid<N> {
    pub fn from_fn(
        width: usize,
        height: usize,
        mut value: impl FnMut(usize, usize) -> [f32; N],
    ) -> Self {
        let mut data = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                data.push(value(x, y));
            }
        }
        Self {
            width,
            height,
            data,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn texel(&self, x: isize, y: isize) -> [f32; N] {
        let column = x.clamp(0, self.width as isize - 1) as usize;
        let row = y.clamp(0, self.height as isize - 1) as usize;
        self.data[row * self.width + column]
    }

    pub fn at(&self, u: f32, v: f32) -> [f32; N] {
        let x = u * self.width as f32 - 0.5;
        let y = v * self.height as f32 - 0.5;
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let (x0, y0) = (x0 as isize, y0 as isize);
        let top = lerp(self.texel(x0, y0), self.texel(x0 + 1, y0), fx);
        let bottom = lerp(self.texel(x0, y0 + 1), self.texel(x0 + 1, y0 + 1), fx);
        lerp(top, bottom, fy)
    }
}

pub fn lerp<const N: usize>(from: [f32; N], to: [f32; N], amount: f32) -> [f32; N] {
    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * amount)
}
