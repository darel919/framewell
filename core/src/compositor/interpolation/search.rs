use super::grid::Grid;
use super::luma::quantise;

pub const MAX_MOTION: f32 = 64.0;
const WINDOW: i32 = 2;
const DISTANCE_PENALTY: f32 = 0.002;
const STILL_BIAS: f32 = 0.02;

pub struct Level<'a> {
    pub from: &'a Grid<1>,
    pub to: &'a Grid<1>,
    pub full_texel: [f32; 2],
    pub step: f32,
}

pub fn store(motion: f32) -> f32 {
    (quantise(motion / (2.0 * MAX_MOTION) + 0.5) - 0.5) * 2.0 * MAX_MOTION
}

pub fn search(level: &Level, guess: Option<&Grid<2>>, cells: (usize, usize)) -> Grid<2> {
    Grid::from_fn(cells.0, cells.1, |x, y| {
        let uv = [
            (x as f32 + 0.5) / cells.0 as f32,
            (y as f32 + 0.5) / cells.1 as f32,
        ];
        let start = guess.map_or([0.0; 2], |field| field.at(uv[0], uv[1]));
        best_motion(level, uv, start).map(store)
    })
}

fn best_motion(level: &Level, uv: [f32; 2], start: [f32; 2]) -> [f32; 2] {
    let mut best = start;
    let mut best_cost = cost(level, uv, start);
    for dy in -WINDOW..=WINDOW {
        for dx in -WINDOW..=WINDOW {
            let candidate = [
                (start[0] + dx as f32 * level.step).clamp(-MAX_MOTION, MAX_MOTION),
                (start[1] + dy as f32 * level.step).clamp(-MAX_MOTION, MAX_MOTION),
            ];
            let offset = (candidate[0] - start[0]).hypot(candidate[1] - start[1]);
            let value = cost(level, uv, candidate) + DISTANCE_PENALTY * offset;
            if value < best_cost {
                best_cost = value;
                best = candidate;
            }
        }
    }
    if cost(level, uv, [0.0; 2]) <= best_cost + STILL_BIAS {
        best = [0.0; 2];
    }
    best
}

fn cost(level: &Level, uv: [f32; 2], motion: [f32; 2]) -> f32 {
    let half = [
        0.5 * motion[0] * level.full_texel[0],
        0.5 * motion[1] * level.full_texel[1],
    ];
    let mut total = 0.0;
    for dy in -WINDOW..=WINDOW {
        for dx in -WINDOW..=WINDOW {
            let u = uv[0] + dx as f32 * level.step * level.full_texel[0];
            let v = uv[1] + dy as f32 * level.step * level.full_texel[1];
            let before = level.from.at(u - half[0], v - half[1])[0];
            let after = level.to.at(u + half[0], v + half[1])[0];
            total += (before - after).abs();
        }
    }
    total
}
