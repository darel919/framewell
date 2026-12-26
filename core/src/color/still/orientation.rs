pub fn oriented<T: Copy>(
    pixels: &[T],
    width: usize,
    height: usize,
    orientation: u16,
) -> Option<(Vec<T>, usize, usize)> {
    if width == 0
        || height == 0
        || !(1..=8).contains(&orientation)
        || pixels.len() != width.checked_mul(height)?
    {
        return None;
    }
    let (out_width, out_height) = if orientation >= 5 {
        (height, width)
    } else {
        (width, height)
    };
    let mut out = Vec::with_capacity(pixels.len());
    for y in 0..out_height {
        for x in 0..out_width {
            let (sx, sy) = source_of(orientation, (x, y), (width, height));
            out.push(*pixels.get(sy * width + sx)?);
        }
    }
    Some((out, out_width, out_height))
}

fn source_of(
    orientation: u16,
    (x, y): (usize, usize),
    (width, height): (usize, usize),
) -> (usize, usize) {
    let (last_x, last_y) = (width - 1, height - 1);
    match orientation {
        2 => (last_x - x, y),
        3 => (last_x - x, last_y - y),
        4 => (x, last_y - y),
        5 => (y, x),
        6 => (y, last_y - x),
        7 => (last_x - y, last_y - x),
        8 => (last_x - y, x),
        _ => (x, y),
    }
}
