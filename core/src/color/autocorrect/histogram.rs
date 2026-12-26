use super::pixel::{self, Rgb};

const BINS: usize = 256;
const LAST_BIN: f32 = (BINS - 1) as f32;
const MEDIAN: f32 = 0.5;

pub struct LumaHistogram {
    counts: [usize; BINS],
    total: usize,
}

impl LumaHistogram {
    pub fn balanced(frames: &[Vec<u32>], balance: Rgb) -> Option<Self> {
        let mut counts = [0; BINS];
        let mut total = 0;
        for frame in frames {
            for &pixel in frame {
                counts[bin_of(pixel, balance)] += 1;
            }
            total += frame.len();
        }
        (total > 0).then_some(Self { counts, total })
    }

    pub fn percentile(&self, fraction: f32) -> f32 {
        let target = ((fraction * self.total as f32).ceil() as usize).clamp(1, self.total);
        let mut cumulative = 0;
        let bin = self
            .counts
            .iter()
            .position(|&count| {
                cumulative += count;
                cumulative >= target
            })
            .unwrap_or(BINS - 1);
        bin as f32 / LAST_BIN
    }

    pub fn median(&self) -> f32 {
        self.percentile(MEDIAN)
    }
}

fn bin_of(pixel: u32, balance: Rgb) -> usize {
    let rgb = pixel::normalized(pixel);
    let balanced: Rgb = std::array::from_fn(|index| (rgb[index] * balance[index]).min(1.0));
    let level = pixel::luma(balanced) * LAST_BIN;
    level.round().clamp(0.0, LAST_BIN) as usize
}
