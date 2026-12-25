pub type Rgb = [f32; 3];

pub fn channels(pixel: u32) -> [u32; 3] {
    [(pixel >> 16) & 0xFF, (pixel >> 8) & 0xFF, pixel & 0xFF]
}

pub fn normalized(pixel: u32) -> Rgb {
    channels(pixel).map(|channel| channel as f32 / 255.0)
}

pub fn luma([red, green, blue]: Rgb) -> f32 {
    0.299 * red + 0.587 * green + 0.114 * blue
}
