use framewell_core::render::grain::{CHANNELS, GrainAtlas, LEVELS, TILE};
use std::sync::OnceLock;

fn atlas() -> &'static GrainAtlas {
    static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
    ATLAS.get_or_init(GrainAtlas::generate)
}

fn field(level: usize, channel: usize) -> Vec<f32> {
    let atlas = atlas();
    (0..TILE * TILE)
        .map(|texel| atlas.fluctuation(level, texel % TILE, texel / TILE, channel))
        .collect()
}

fn mean(values: &[f32]) -> f64 {
    values.iter().map(|&v| f64::from(v)).sum::<f64>() / values.len() as f64
}

fn variance(values: &[f32]) -> f64 {
    let center = mean(values);
    values
        .iter()
        .map(|&v| (f64::from(v) - center).powi(2))
        .sum::<f64>()
        / values.len() as f64
}

fn correlation(a: &[f32], b: &[f32]) -> f64 {
    let (center_a, center_b) = (mean(a), mean(b));
    let covariance = a
        .iter()
        .zip(b)
        .map(|(&x, &y)| (f64::from(x) - center_a) * (f64::from(y) - center_b))
        .sum::<f64>();
    covariance / (variance(a) * variance(b)).sqrt() / a.len() as f64
}

#[test]
fn fluctuation_has_zero_mean_at_every_density() {
    for channel in 0..CHANNELS {
        for level in 0..LEVELS {
            let center = mean(&field(level, channel));
            assert!(
                center.abs() < 0.01,
                "level {level} channel {channel}: mean {center}"
            );
        }
    }
}

#[test]
fn grain_is_strongest_in_midtones_and_vanishes_at_black_and_white() {
    let spread: Vec<f64> = (0..LEVELS)
        .map(|level| variance(&field(level, 0)))
        .collect();
    assert_eq!(spread[0], 0.0);
    assert_eq!(spread[LEVELS - 1], 0.0);
    let peak = (0..LEVELS)
        .max_by(|&a, &b| spread[a].total_cmp(&spread[b]))
        .expect("levels");
    assert!(
        (2..=LEVELS - 3).contains(&peak),
        "peak at level {peak}: {spread:?}"
    );
    assert!(
        spread[1] < spread[2] && spread[2] < spread[3],
        "rising toward mids: {spread:?}"
    );
    assert!(
        spread[LEVELS - 2] < spread[LEVELS - 3],
        "falling toward white: {spread:?}"
    );
}

#[test]
fn dye_layers_are_statistically_independent() {
    let level = LEVELS / 2;
    let layers: Vec<Vec<f32>> = (0..CHANNELS).map(|channel| field(level, channel)).collect();
    for first in 0..CHANNELS {
        for second in first + 1..CHANNELS {
            let rho = correlation(&layers[first], &layers[second]);
            assert!(
                rho.abs() < 0.05,
                "layers {first} and {second}: correlation {rho}"
            );
        }
    }
}

#[test]
fn tile_wraps_without_a_seam() {
    for level in 1..LEVELS - 1 {
        let values = field(level, 0);
        let at = |x: usize, y: usize| f64::from(values[y * TILE + x]);
        let rows = 0..TILE;
        let interior_x: f64 = rows
            .clone()
            .flat_map(|y| (0..TILE - 1).map(move |x| (at(x + 1, y) - at(x, y)).abs()))
            .sum::<f64>()
            / (TILE * (TILE - 1)) as f64;
        let seam_x: f64 = rows
            .clone()
            .map(|y| (at(0, y) - at(TILE - 1, y)).abs())
            .sum::<f64>()
            / TILE as f64;
        let interior_y: f64 = (0..TILE - 1)
            .flat_map(|y| (0..TILE).map(move |x| (at(x, y + 1) - at(x, y)).abs()))
            .sum::<f64>()
            / (TILE * (TILE - 1)) as f64;
        let seam_y: f64 = (0..TILE)
            .map(|x| (at(x, 0) - at(x, TILE - 1)).abs())
            .sum::<f64>()
            / TILE as f64;
        assert!(
            seam_x < 1.5 * interior_x,
            "level {level}: horizontal seam {seam_x} vs {interior_x}"
        );
        assert!(
            seam_y < 1.5 * interior_y,
            "level {level}: vertical seam {seam_y} vs {interior_y}"
        );
    }
}
