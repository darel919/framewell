use crate::model::ColourTags;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gamut {
    Rec709,
    DisplayP3,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    width: usize,
    height: usize,
    pixels: Vec<[f32; 4]>,
    colour: Option<ColourTags>,
    still: Option<Gamut>,
}

impl Frame {
    pub fn new(width: usize, height: usize, pixels: Vec<[f32; 4]>) -> Option<Self> {
        let fits = width > 0 && height > 0 && pixels.len() == width * height;
        fits.then_some(Self {
            width,
            height,
            pixels,
            colour: None,
            still: None,
        })
    }

    pub fn from_fn(
        width: usize,
        height: usize,
        mut pixel: impl FnMut(usize, usize) -> [f32; 4],
    ) -> Self {
        let mut pixels = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                pixels.push(pixel(x, y));
            }
        }
        Self {
            width,
            height,
            pixels,
            colour: None,
            still: None,
        }
    }

    pub fn as_still(self, gamut: Gamut) -> Self {
        Self {
            still: Some(gamut),
            ..self
        }
    }

    pub fn still_gamut(&self) -> Option<Gamut> {
        self.still
    }

    pub fn with_colour(self, colour: Option<ColourTags>) -> Self {
        Self { colour, ..self }
    }

    pub fn converted(
        &self,
        colour: Option<ColourTags>,
        convert: impl Fn([f32; 3]) -> [f32; 3],
    ) -> Self {
        Self::from_fn(self.width, self.height, |x, y| {
            let [red, green, blue, alpha] = self.pixel(x, y);
            let [red, green, blue] = convert([red, green, blue]);
            [red, green, blue, alpha]
        })
        .with_colour(colour)
    }

    pub fn colour(&self) -> Option<ColourTags> {
        self.colour
    }

    pub fn with_alpha(mut self, weight: impl Fn(usize, usize, usize, usize) -> f32) -> Self {
        for (index, pixel) in self.pixels.iter_mut().enumerate() {
            pixel[3] *= weight(
                index % self.width,
                index / self.width,
                self.width,
                self.height,
            );
        }
        self
    }

    pub fn flattened_onto_black(&self) -> Self {
        Self::from_fn(self.width, self.height, |x, y| {
            let [red, green, blue, alpha] = self.pixel(x, y);
            [red * alpha, green * alpha, blue * alpha, 1.0]
        })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn pixel(&self, x: usize, y: usize) -> [f32; 4] {
        self.pixels[y * self.width + x]
    }

    pub(super) fn texel_clamped(&self, x: isize, y: isize) -> [f32; 4] {
        let column = x.clamp(0, self.width as isize - 1) as usize;
        let row = y.clamp(0, self.height as isize - 1) as usize;
        self.pixels[row * self.width + column]
    }
}
