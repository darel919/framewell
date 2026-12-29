use super::grid::Grid;

const WEIGHTS: [f32; 3] = [0.2126, 0.7152, 0.0722];
const TAPS: [(f32, f32); 4] = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];

pub fn quantise(value: f32) -> f32 {
    (value.clamp(0.0, 1.0) * 255.0).round() / 255.0
}

pub fn plane(source: &Grid<4>, width: u32, height: u32, divisor: u32) -> Grid<1> {
    let (width, height) = (width as usize, height as usize);
    let stride = divisor as f32 / 4.0;
    let texel = [
        stride / source.width() as f32,
        stride / source.height() as f32,
    ];
    Grid::from_fn(width, height, |x, y| {
        let u = (x as f32 + 0.5) / width as f32;
        let v = (y as f32 + 0.5) / height as f32;
        let sum: f32 = TAPS
            .iter()
            .map(|(dx, dy)| luma(source.at(u + dx * texel[0], v + dy * texel[1])))
            .sum();
        [quantise(0.25 * sum)]
    })
}

fn luma(rgba: [f32; 4]) -> f32 {
    rgba.iter().zip(WEIGHTS).map(|(c, w)| c * w).sum()
}
