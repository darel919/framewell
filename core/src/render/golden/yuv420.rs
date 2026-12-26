const KR: f32 = 0.2126;
const KB: f32 = 0.0722;
const KG: f32 = 1.0 - KR - KB;

pub fn project(width: usize, pixels: &[[u8; 4]]) -> Option<Vec<[u8; 4]>> {
    if width == 0 || !width.is_multiple_of(2) || !pixels.len().is_multiple_of(width) {
        return None;
    }
    let height = pixels.len() / width;
    if !height.is_multiple_of(2) {
        return None;
    }
    let yuv: Vec<[f32; 3]> = pixels.iter().copied().map(to_yuv).collect();
    yuv.iter()
        .enumerate()
        .map(|(index, &[luma, _, _])| {
            let (x, y) = (index % width, index / width);
            let [cb, cr] = block_mean(&yuv, width, x - x % 2, y - y % 2)?;
            Some(from_yuv(luma, cb, cr))
        })
        .collect()
}

fn block_mean(yuv: &[[f32; 3]], width: usize, x: usize, y: usize) -> Option<[f32; 2]> {
    let first = y * width + x;
    let mut sum = [0.0; 2];
    for index in [first, first + 1, first + width, first + width + 1] {
        let [_, cb, cr] = *yuv.get(index)?;
        sum[0] += cb;
        sum[1] += cr;
    }
    Some(sum.map(|total| total / 4.0))
}

fn to_yuv([red, green, blue, _]: [u8; 4]) -> [f32; 3] {
    let [r, g, b] = [red, green, blue].map(|channel| f32::from(channel) / 255.0);
    let luma = KR * r + KG * g + KB * b;
    [
        luma,
        (b - luma) / (2.0 * (1.0 - KB)),
        (r - luma) / (2.0 * (1.0 - KR)),
    ]
}

fn from_yuv(luma: f32, cb: f32, cr: f32) -> [u8; 4] {
    let red = luma + cr * 2.0 * (1.0 - KR);
    let blue = luma + cb * 2.0 * (1.0 - KB);
    let green = (luma - KR * red - KB * blue) / KG;
    let [r, g, b] =
        [red, green, blue].map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u8);
    [r, g, b, 255]
}
