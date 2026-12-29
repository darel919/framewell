pub fn coordinates(width: usize, height: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..height).flat_map(move |y| (0..width).map(move |x| (x, y)))
}

pub fn rgba_bytes(argb: &[i32]) -> Vec<u8> {
    argb.iter()
        .flat_map(|pixel| {
            let [a, r, g, b] = pixel.to_be_bytes();
            [r, g, b, a]
        })
        .collect()
}

pub fn within_tolerance(
    name: &str,
    capture: &[u8],
    expected: &[[u8; 4]],
    width: usize,
    tolerance: u8,
) -> Result<(), String> {
    let length = expected.len() * 4;
    if capture.len() != length {
        return Err(format!(
            "{name}: capture has {} bytes, expected {length}",
            capture.len()
        ));
    }
    if width == 0 {
        return Err(format!("{name}: invalid width"));
    }
    for (index, (actual, want)) in capture.as_chunks::<4>().0.iter().zip(expected).enumerate() {
        if actual
            .iter()
            .zip(want)
            .any(|(a, b)| a.abs_diff(*b) > tolerance)
        {
            return Err(format!(
                "{name}: pixel ({}, {}) captured {actual:?}, expected {want:?}, tolerance {tolerance}",
                index % width,
                index / width
            ));
        }
    }
    Ok(())
}
