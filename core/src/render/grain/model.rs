use super::random::SplitMix64;
use super::raster;
use super::{LEVELS, TILE};
use std::f64::consts::PI;

const MEDIAN_RADIUS: f64 = 1.0;
const RADIUS_LOG_SIGMA: f64 = 0.35;
const TOP_DENSITY_LEVEL: usize = LEVELS - 2;

pub struct Grain {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub mark: f64,
}

pub fn fluctuation_levels(seed: u64) -> Vec<Vec<f32>> {
    let mut rng = SplitMix64::new(seed);
    let top = intensity(density(TOP_DENSITY_LEVEL));
    let grains = sample_grains(&mut rng, top);
    (0..LEVELS)
        .map(|level| level_fluctuation(&grains, level, top))
        .collect()
}

fn density(level: usize) -> f64 {
    level as f64 / (LEVELS - 1) as f64
}

fn intensity(density: f64) -> f64 {
    -(1.0 - density).ln() / (PI * mean_square_radius())
}

fn mean_square_radius() -> f64 {
    (2.0 * (MEDIAN_RADIUS.ln() + RADIUS_LOG_SIGMA * RADIUS_LOG_SIGMA)).exp()
}

fn sample_grains(rng: &mut SplitMix64, top_intensity: f64) -> Vec<Grain> {
    let area = (TILE * TILE) as f64;
    let count = rng.poisson(top_intensity * area);
    (0..count).map(|_| sample_grain(rng)).collect()
}

fn sample_grain(rng: &mut SplitMix64) -> Grain {
    Grain {
        x: (rng.unit() * TILE as f64) as f32,
        y: (rng.unit() * TILE as f64) as f32,
        radius: (MEDIAN_RADIUS * (RADIUS_LOG_SIGMA * rng.normal()).exp()) as f32,
        mark: rng.unit(),
    }
}

fn level_fluctuation(grains: &[Grain], level: usize, top_intensity: f64) -> Vec<f32> {
    if level == LEVELS - 1 {
        return vec![0.0; TILE * TILE];
    }
    let keep = intensity(density(level)) / top_intensity;
    let mask = raster::coverage(grains.iter().filter(|grain| grain.mark < keep));
    let blurred = raster::blur(&raster::area_average(&mask));
    let tile_density =
        blurred.iter().map(|&value| f64::from(value)).sum::<f64>() / blurred.len() as f64;
    blurred
        .iter()
        .map(|&value| (f64::from(value) - tile_density) as f32)
        .collect()
}
