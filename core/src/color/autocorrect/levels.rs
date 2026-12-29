use super::histogram::LumaHistogram;

const LOW_PERCENTILE: f32 = 0.01;
const HIGH_PERCENTILE: f32 = 0.99;
const BLACK_DEADBAND: f32 = 0.03;
const MAX_BLACK: f32 = 0.25;
const WHITE_DEADBAND: f32 = 0.03;
const MIN_WHITE: f32 = 0.7;
const MID_BAND_LOW: f32 = 0.35;
const MID_BAND_HIGH: f32 = 0.55;
const MIN_GAMMA: f32 = 0.5;
const MAX_GAMMA: f32 = 2.0;
const MIN_MAPPED: f32 = 1.0 / 255.0;

pub struct Levels {
    pub black: f32,
    pub white: f32,
    pub gamma: f32,
}

pub fn solve(histogram: &LumaHistogram) -> Levels {
    let black = (histogram.percentile(LOW_PERCENTILE) - BLACK_DEADBAND).clamp(0.0, MAX_BLACK);
    let white = (histogram.percentile(HIGH_PERCENTILE) + WHITE_DEADBAND).clamp(MIN_WHITE, 1.0);
    let mapped = ((histogram.median() - black) / (white - black)).clamp(MIN_MAPPED, 1.0);
    Levels {
        black,
        white,
        gamma: exposure_gamma(mapped),
    }
}

fn exposure_gamma(mapped: f32) -> f32 {
    let target = mapped.clamp(MID_BAND_LOW, MID_BAND_HIGH);
    (ln(mapped) / ln(target)).clamp(MIN_GAMMA, MAX_GAMMA)
}

fn ln(value: f32) -> f32 {
    f64::from(value).ln() as f32
}
