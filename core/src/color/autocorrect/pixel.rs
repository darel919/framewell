pub type Rgb = [f32; 3];

pub fn channels(pixel: u32) -> [u32; 3] {
    [(pixel >> 16) & 0xFF, (pixel >> 8) & 0xFF, pixel & 0xFF]
}

pub fn normalized(pixel: u32) -> Rgb {
    channels(pixel).map(|channel| channel as f32 / 255.0)
}

pub fn luma([red, green, blue]: Rgb) -> f32 {
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

#[cfg(test)]
mod tests {
    use super::luma;

    #[test]
    fn signal_luma_uses_rec709_weights() {
        assert!((luma([1.0, 0.0, 0.0]) - 0.2126).abs() < 1e-7);
        assert!((luma([0.0, 1.0, 0.0]) - 0.7152).abs() < 1e-7);
        assert!((luma([0.0, 0.0, 1.0]) - 0.0722).abs() < 1e-7);
    }
}
