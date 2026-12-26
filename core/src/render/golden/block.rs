use crate::compositor::Frame;

pub const BLOCK: usize = 64;

pub fn upscale(frame: &Frame) -> Frame {
    Frame::from_fn(frame.width() * BLOCK, frame.height() * BLOCK, |x, y| {
        frame.pixel(x / BLOCK, y / BLOCK)
    })
    .with_colour(frame.colour())
}

pub fn sample_centres(decoded: &Frame, (width, height): (usize, usize)) -> Result<Frame, String> {
    let (expected_width, expected_height) = (width * BLOCK, height * BLOCK);
    if (decoded.width(), decoded.height()) != (expected_width, expected_height) {
        return Err(format!(
            "the decoded frame is {}x{}, expected {expected_width}x{expected_height}",
            decoded.width(),
            decoded.height()
        ));
    }
    let centre = BLOCK / 2;
    Ok(Frame::from_fn(width, height, |x, y| {
        decoded.pixel(x * BLOCK + centre, y * BLOCK + centre)
    })
    .with_colour(decoded.colour()))
}
