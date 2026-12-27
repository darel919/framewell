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

#[cfg(test)]
#[test]
fn pq_and_hlg_block_centres_keep_adjacent_ten_bit_codes() {
    use crate::model::{ColourStandard, ColourTags, ColourTransfer};

    for transfer in [ColourTransfer::Pq, ColourTransfer::Hlg] {
        let original = Frame::from_fn(2, 2, |x, y| {
            [
                (769 + x + 2 * y) as f32 / 1023.0,
                513.0 / 1023.0,
                129.0 / 1023.0,
                1.0,
            ]
        })
        .with_colour(Some(ColourTags {
            standard: ColourStandard::Bt2020,
            transfer,
        }));
        let expanded = upscale(&original);
        let decoded = Frame::from_fn(expanded.width(), expanded.height(), |x, y| {
            let pixel = expanded.pixel(x, y);
            if x % BLOCK == 0 || y % BLOCK == 0 {
                [0.0, 0.0, 0.0, 1.0]
            } else {
                pixel
            }
        })
        .with_colour(expanded.colour());
        assert_eq!(
            sample_centres(&decoded, (2, 2)).expect("HDR block dimensions"),
            original
        );
    }
}
