pub fn accumulate(steps: &[(i32, i32)]) -> Vec<[f32; 2]> {
    let mut position = [0.0_f32; 2];
    let mut path = Vec::with_capacity(steps.len() + 1);
    path.push(position);
    for &(dx, dy) in steps {
        position[0] += dx as f32;
        position[1] += dy as f32;
        path.push(position);
    }
    path
}

pub fn smooth(times: &[i64], path: &[[f32; 2]], half_window_us: i64) -> Vec<[f32; 2]> {
    times
        .iter()
        .map(|&centre| window_mean(times, path, centre, half_window_us))
        .collect()
}

fn window_mean(times: &[i64], path: &[[f32; 2]], centre: i64, half_window_us: i64) -> [f32; 2] {
    let (sum, count) = times
        .iter()
        .zip(path)
        .filter(|(time, _)| (**time - centre).abs() <= half_window_us)
        .fold(([0.0_f32; 2], 0_u32), |(sum, count), (_, point)| {
            ([sum[0] + point[0], sum[1] + point[1]], count + 1)
        });
    let divisor = count.max(1) as f32;
    [sum[0] / divisor, sum[1] / divisor]
}
