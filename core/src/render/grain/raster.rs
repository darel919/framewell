use super::TILE;
use super::model::Grain;
use std::ops::RangeInclusive;

const SUPERSAMPLE: usize = 4;
const SUB_TILE: usize = TILE * SUPERSAMPLE;
const BLUR_SIGMA: f64 = 0.6;
const BLUR_RADIUS: usize = 2;

pub fn coverage<'a>(grains: impl Iterator<Item = &'a Grain>) -> Vec<bool> {
    let mut mask = vec![false; SUB_TILE * SUB_TILE];
    for grain in grains {
        stamp(&mut mask, grain);
    }
    mask
}

pub fn area_average(mask: &[bool]) -> Vec<f32> {
    let weight = 1.0 / (SUPERSAMPLE * SUPERSAMPLE) as f32;
    (0..TILE * TILE)
        .map(|texel| {
            let (x, y) = (texel % TILE, texel / TILE);
            let covered = (0..SUPERSAMPLE)
                .flat_map(|dy| {
                    (0..SUPERSAMPLE)
                        .map(move |dx| (y * SUPERSAMPLE + dy) * SUB_TILE + x * SUPERSAMPLE + dx)
                })
                .filter(|&index| mask[index])
                .count();
            covered as f32 * weight
        })
        .collect()
}

pub fn blur(values: &[f32]) -> Vec<f32> {
    let kernel = gaussian_kernel();
    let across: Vec<f32> = (0..TILE * TILE)
        .map(|texel| {
            let (x, y) = (texel % TILE, texel / TILE);
            kernel
                .iter()
                .enumerate()
                .map(|(tap, weight)| weight * values[y * TILE + wrap(x, tap)])
                .sum()
        })
        .collect();
    (0..TILE * TILE)
        .map(|texel| {
            let (x, y) = (texel % TILE, texel / TILE);
            kernel
                .iter()
                .enumerate()
                .map(|(tap, weight)| weight * across[wrap(y, tap) * TILE + x])
                .sum()
        })
        .collect()
}

fn stamp(mask: &mut [bool], grain: &Grain) {
    let scale = SUPERSAMPLE as f32;
    let reach = grain.radius;
    let columns = sub_span((grain.x - reach) * scale, (grain.x + reach) * scale);
    let rows = sub_span((grain.y - reach) * scale, (grain.y + reach) * scale);
    for row in rows {
        let dy = wrapped_delta((row as f32 + 0.5) / scale - grain.y);
        if dy.abs() > reach {
            continue;
        }
        for column in columns.clone() {
            let dx = wrapped_delta((column as f32 + 0.5) / scale - grain.x);
            if dx * dx + dy * dy <= reach * reach {
                mask[wrap_sub(row) * SUB_TILE + wrap_sub(column)] = true;
            }
        }
    }
}

fn sub_span(low: f32, high: f32) -> RangeInclusive<isize> {
    low.floor() as isize..=high.ceil() as isize
}

fn wrap_sub(index: isize) -> usize {
    index.rem_euclid(SUB_TILE as isize) as usize
}

fn wrapped_delta(delta: f32) -> f32 {
    let tile = TILE as f32;
    (delta + tile / 2.0).rem_euclid(tile) - tile / 2.0
}

fn gaussian_kernel() -> Vec<f32> {
    let radius = BLUR_RADIUS as isize;
    let weights: Vec<f64> = (-radius..=radius)
        .map(|offset| (-((offset * offset) as f64) / (2.0 * BLUR_SIGMA * BLUR_SIGMA)).exp())
        .collect();
    let total: f64 = weights.iter().sum();
    weights
        .iter()
        .map(|weight| (weight / total) as f32)
        .collect()
}

fn wrap(index: usize, tap: usize) -> usize {
    (index + TILE + tap - BLUR_RADIUS) % TILE
}
