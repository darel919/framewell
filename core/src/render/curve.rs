const LUT_LEN: usize = 256;

pub fn curve_lut(points: &[[f32; 2]]) -> [f32; LUT_LEN] {
    let knots = sorted_knots(points);
    if knots.len() < 2 {
        return std::array::from_fn(sample_position);
    }
    let slopes = monotone_slopes(&knots);
    std::array::from_fn(|index| evaluate(&knots, &slopes, sample_position(index)))
}

fn sample_position(index: usize) -> f32 {
    index as f32 / (LUT_LEN - 1) as f32
}

fn sorted_knots(points: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut knots: Vec<[f32; 2]> = points
        .iter()
        .copied()
        .filter(|[x, y]| x.is_finite() && y.is_finite())
        .collect();
    knots.sort_by(|a, b| a[0].total_cmp(&b[0]));
    knots.dedup_by(|later, kept| later[0] == kept[0]);
    knots
}

fn monotone_slopes(knots: &[[f32; 2]]) -> Vec<f32> {
    let last = knots.len() - 1;
    let deltas: Vec<f32> = knots
        .windows(2)
        .map(|pair| (pair[1][1] - pair[0][1]) / (pair[1][0] - pair[0][0]))
        .collect();
    let mut slopes = vec![0.0; knots.len()];
    slopes[0] = deltas[0];
    slopes[last] = deltas[last - 1];
    for index in 1..last {
        if deltas[index - 1] * deltas[index] > 0.0 {
            slopes[index] = 0.5 * (deltas[index - 1] + deltas[index]);
        }
    }
    for (index, &delta) in deltas.iter().enumerate() {
        enforce_monotone(&mut slopes, index, delta);
    }
    slopes
}

fn enforce_monotone(slopes: &mut [f32], index: usize, delta: f32) {
    if delta == 0.0 {
        slopes[index] = 0.0;
        slopes[index + 1] = 0.0;
        return;
    }
    let alpha = slopes[index] / delta;
    let beta = slopes[index + 1] / delta;
    let magnitude_sq = alpha * alpha + beta * beta;
    if magnitude_sq > 9.0 {
        let scale = 3.0 / magnitude_sq.sqrt();
        slopes[index] = scale * alpha * delta;
        slopes[index + 1] = scale * beta * delta;
    }
}

fn evaluate(knots: &[[f32; 2]], slopes: &[f32], x: f32) -> f32 {
    let first = knots[0];
    let last = knots[knots.len() - 1];
    if x <= first[0] {
        return first[1];
    }
    if x >= last[0] {
        return last[1];
    }
    let index = knots.partition_point(|knot| knot[0] <= x) - 1;
    hermite(
        knots[index],
        knots[index + 1],
        slopes[index],
        slopes[index + 1],
        x,
    )
}

fn hermite(left: [f32; 2], right: [f32; 2], left_slope: f32, right_slope: f32, x: f32) -> f32 {
    let width = right[0] - left[0];
    let t = (x - left[0]) / width;
    let t2 = t * t;
    let t3 = t2 * t;
    (2.0 * t3 - 3.0 * t2 + 1.0) * left[1]
        + (t3 - 2.0 * t2 + t) * width * left_slope
        + (-2.0 * t3 + 3.0 * t2) * right[1]
        + (t3 - t2) * width * right_slope
}
