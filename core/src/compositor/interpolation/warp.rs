use super::grid::{Grid, lerp};

const MISMATCH_FROM: f32 = 0.15;
const MISMATCH_TO: f32 = 0.4;

pub fn warp(field: &Grid<2>, from: &Grid<4>, to: &Grid<4>, mix: f32) -> Grid<4> {
    let (width, height) = (from.width(), from.height());
    Grid::from_fn(width, height, |x, y| {
        let u = (x as f32 + 0.5) / width as f32;
        let v = (y as f32 + 0.5) / height as f32;
        let [mx, my] = field.at(u, v);
        let motion = [mx / width as f32, my / height as f32];
        let before = from.at(u - mix * motion[0], v - mix * motion[1]);
        let after = to.at(u + (1.0 - mix) * motion[0], v + (1.0 - mix) * motion[1]);
        let moved = lerp(before, after, mix);
        let plain = lerp(
            from.texel(x as isize, y as isize),
            to.texel(x as isize, y as isize),
            mix,
        );
        let mismatch = (0..3).map(|i| (before[i] - after[i]).abs()).sum::<f32>() * 0.3333;
        lerp(moved, plain, smoothstep(mismatch))
    })
}

fn smoothstep(value: f32) -> f32 {
    let t = ((value - MISMATCH_FROM) / (MISMATCH_TO - MISMATCH_FROM)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
