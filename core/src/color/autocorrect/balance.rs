use super::pixel::{self, Rgb};

const MIDTONE_MIN: f32 = 0.1;
const MIDTONE_MAX: f32 = 0.9;
const MIN_MIDTONE_SHARE: f64 = 0.02;
const MAX_GAIN: f32 = 1.5;
const MIN_MEAN: f64 = 1e-3;
const NEUTRAL: Rgb = [1.0; 3];

pub fn gray_world(frames: &[Vec<u32>]) -> Rgb {
    let pixels: usize = frames.iter().map(Vec::len).sum();
    let (sums, count) = frames
        .iter()
        .flatten()
        .copied()
        .map(pixel::normalized)
        .filter(|&rgb| is_midtone(rgb))
        .fold(([0.0_f64; 3], 0_usize), |(sums, count), rgb| {
            (
                std::array::from_fn(|index| sums[index] + f64::from(rgb[index])),
                count + 1,
            )
        });
    if count == 0 || (count as f64) < pixels as f64 * MIN_MIDTONE_SHARE {
        return NEUTRAL;
    }
    let samples = count as f64;
    balance_of(sums.map(|sum| sum / samples))
}

fn is_midtone(rgb: Rgb) -> bool {
    (MIDTONE_MIN..=MIDTONE_MAX).contains(&pixel::luma(rgb))
}

fn balance_of(means: [f64; 3]) -> Rgb {
    let average = (means[0] + means[1] + means[2]) / 3.0;
    means.map(|mean| gain_of(average, mean))
}

fn gain_of(average: f64, mean: f64) -> f32 {
    ((average / mean.max(MIN_MEAN)) as f32).clamp(1.0 / MAX_GAIN, MAX_GAIN)
}
