use super::frames::Luma;

const STRIDE: usize = 2;
const RANGE_DIVISOR: usize = 10;
const MIN_RANGE: usize = 2;
const MAX_RANGE_DIVISOR: usize = 4;

pub fn displacement(previous: &Luma, current: &Luma) -> (i32, i32) {
    let range = search_range(previous);
    let shifts = (-range..=range).flat_map(|dy| (-range..=range).map(move |dx| (dx, dy)));
    let zero = cost(previous, current, (0, 0), range);
    shifts
        .fold(((0, 0), zero), |best, shift| {
            let candidate = cost(previous, current, shift, range);
            if candidate < best.1 {
                (shift, candidate)
            } else {
                best
            }
        })
        .0
}

fn search_range(luma: &Luma) -> i32 {
    let shortest = luma.width.min(luma.height);
    let range = (luma.width / RANGE_DIVISOR)
        .max(MIN_RANGE)
        .min(shortest / MAX_RANGE_DIVISOR);
    i32::try_from(range).unwrap_or(0)
}

fn cost(previous: &Luma, current: &Luma, (dx, dy): (i32, i32), range: i32) -> u64 {
    let margin = range.unsigned_abs() as usize;
    let width = previous.width;
    let height = previous.height;
    (margin..height - margin)
        .step_by(STRIDE)
        .flat_map(|y| {
            (margin..width - margin)
                .step_by(STRIDE)
                .map(move |x| (x, y))
        })
        .map(|(x, y)| {
            let shifted_x = (x as i32 + dx) as usize;
            let shifted_y = (y as i32 + dy) as usize;
            let before = previous.pixels[y * width + x];
            let after = current.pixels[shifted_y * width + shifted_x];
            u64::from(before.abs_diff(after))
        })
        .sum()
}
