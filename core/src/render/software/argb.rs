#[cfg(any(target_os = "android", test))]
use crate::color::master::preview_composite;
#[cfg(any(target_os = "android", test))]
use crate::compositor::Domain;
use crate::compositor::Frame;

pub fn frame_from_argb(width: usize, height: usize, pixels: &[i32]) -> Option<Frame> {
    Frame::new(width, height, pixels.iter().copied().map(unpack).collect())
}

pub fn argb_from_frame(frame: &Frame) -> Vec<i32> {
    (0..frame.height())
        .flat_map(|y| (0..frame.width()).map(move |x| pack(frame.pixel(x, y))))
        .collect()
}

#[cfg(any(target_os = "android", test))]
pub(super) fn preview_argb_into(
    frame: &Frame,
    domain: Domain,
    output: &mut [i32],
) -> Result<usize, String> {
    let count = frame
        .width()
        .checked_mul(frame.height())
        .ok_or_else(|| "softwarePreview.frameSizeOverflow".to_owned())?;
    if output.len() < count {
        return Err(format!(
            "softwarePreview.bufferTooSmall: expected {count} pixels, holds {}",
            output.len()
        ));
    }
    let mut index = 0;
    for y in 0..frame.height() {
        for x in 0..frame.width() {
            let [red, green, blue, alpha] = frame.pixel(x, y);
            let pixel = match domain {
                Domain::Display => [red, green, blue, alpha],
                Domain::Mastered(master) => {
                    let code = preview_composite(
                        master,
                        [red, green, blue].map(|value| f64::from(value) * f64::from(alpha)),
                    );
                    [code[0], code[1], code[2], 1.0]
                }
            };
            output[index] = pack(pixel);
            index += 1;
        }
    }
    Ok(count)
}

fn unpack(pixel: i32) -> [f32; 4] {
    let channel = |shift: u32| ((pixel >> shift) & 0xff) as f32 / 255.0;
    [channel(16), channel(8), channel(0), channel(24)]
}

fn pack([red, green, blue, alpha]: [f32; 4]) -> i32 {
    let byte = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u32;
    ((byte(alpha) << 24) | (byte(red) << 16) | (byte(green) << 8) | byte(blue)) as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::master::Master;

    #[test]
    fn preview_pixels_written_into_a_reused_buffer_match_the_frame_path() {
        let frame = Frame::from_fn(2, 1, |x, _| {
            if x == 0 {
                [0.25, 0.5, 0.75, 0.5]
            } else {
                [0.9, 0.2, 0.1, 1.0]
            }
        });
        for domain in [Domain::Display, Domain::Mastered(Master::Sdr)] {
            let expected =
                argb_from_frame(&super::super::frame::encode_preview(frame.clone(), domain));
            let mut output = [i32::MIN; 3];
            assert_eq!(
                preview_argb_into(&frame, domain, &mut output),
                Ok(expected.len())
            );
            assert_eq!(&output[..expected.len()], expected.as_slice());
            assert_eq!(output[2], i32::MIN);
        }
    }
}
