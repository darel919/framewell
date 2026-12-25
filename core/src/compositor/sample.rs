use super::frame::Frame;

pub fn sample(frame: &Frame, uv: [f32; 2]) -> [f32; 4] {
    let x = uv[0] * frame.width() as f32 - 0.5;
    let y = (1.0 - uv[1]) * frame.height() as f32 - 0.5;
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let taps: [(isize, isize, f32); 4] = [
        (0, 0, (1.0 - fx) * (1.0 - fy)),
        (1, 0, fx * (1.0 - fy)),
        (0, 1, (1.0 - fx) * fy),
        (1, 1, fx * fy),
    ];
    let mut total = [0.0_f32; 4];
    for (dx, dy, weight) in taps {
        let texel = frame.texel_clamped(x0 as isize + dx, y0 as isize + dy);
        let alpha = texel[3];
        let premultiplied = [texel[0] * alpha, texel[1] * alpha, texel[2] * alpha, alpha];
        for (sum, value) in total.iter_mut().zip(premultiplied) {
            *sum += weight * value;
        }
    }
    if total[3] <= 0.0 {
        return [0.0; 4];
    }
    [
        total[0] / total[3],
        total[1] / total[3],
        total[2] / total[3],
        total[3],
    ]
}
