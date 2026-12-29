use super::{MASK_PIXELS, MASK_SIDE};
use crate::compositor::Frame;

#[cfg(any(test, target_os = "android"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChannelOrder {
    Interleaved,
    Planar,
}

#[cfg(target_os = "android")]
pub(crate) fn input_order(route: &str) -> Result<ChannelOrder, String> {
    match route {
        "NPU" => Ok(ChannelOrder::Planar),
        "GPU" | "CPU" => Ok(ChannelOrder::Interleaved),
        _ => Err(format!("Matting has no input layout for the {route} route")),
    }
}

#[cfg(any(test, target_os = "android"))]
pub(crate) fn model_input(frame: &Frame, order: ChannelOrder) -> Vec<f32> {
    use super::MODEL_SIDE;
    let mut rgb = Vec::with_capacity(MODEL_SIDE * MODEL_SIDE * 3);
    for y in 0..MODEL_SIDE {
        for x in 0..MODEL_SIDE {
            let x = x * frame.width() / MODEL_SIDE;
            let y = y * frame.height() / MODEL_SIDE;
            let [r, g, b, _] = frame.pixel(x, y);
            rgb.extend([r, g, b].map(rec709_to_srgb));
        }
    }
    match order {
        ChannelOrder::Interleaved => rgb,
        ChannelOrder::Planar => (0..3)
            .flat_map(|channel| rgb.iter().skip(channel).step_by(3).copied())
            .collect(),
    }
}

#[cfg(any(test, target_os = "android"))]
fn rec709_to_srgb(code: f32) -> f32 {
    let linear = crate::color::rec709::eotf(f64::from(code.clamp(0.0, 1.0)));
    if linear <= 0.003_130_8 {
        (12.92 * linear) as f32
    } else {
        (1.055 * linear.powf(1.0 / 2.4) - 0.055) as f32
    }
}

#[cfg(any(test, target_os = "android"))]
pub(super) fn smooth(mask: &[f32], previous: &[u8]) -> Result<Vec<u8>, String> {
    use super::MODEL_SIDE;
    if mask.len() != MODEL_SIDE * MODEL_SIDE || mask.iter().any(|sample| !sample.is_finite()) {
        return Err("LiteRT produced an invalid person mask".into());
    }
    let step = MODEL_SIDE / MASK_SIDE;
    Ok((0..MASK_PIXELS)
        .map(|index| {
            let start = (index / MASK_SIDE * MODEL_SIDE + index % MASK_SIDE) * step;
            let sum: f32 = mask
                .as_chunks::<MODEL_SIDE>()
                .0
                .iter()
                .skip(start / MODEL_SIDE)
                .take(step)
                .flat_map(|row| row.iter().skip(start % MODEL_SIDE).take(step))
                .map(|value| value.clamp(0.0, 1.0))
                .sum();
            let confidence = sum / (step * step) as f32;
            let current = ((confidence - 0.05) / 0.9).clamp(0.0, 1.0) * 255.0;
            let filtered = previous.get(index).map_or(current, |&last| {
                let last = f32::from(last);
                if (current - last).abs() >= 96.0 {
                    current
                } else {
                    last * 0.4 + current * 0.6
                }
            });
            filtered.round() as u8
        })
        .collect())
}

pub(super) fn apply(frame: Frame, mask: &[f32; MASK_PIXELS]) -> Frame {
    frame.with_alpha(|x, y, width, height| {
        let (x0, x1, fx) = sample_axis(x, width);
        let (y0, y1, fy) = sample_axis(y, height);
        let top = mask[y0 * MASK_SIDE + x0] * (1.0 - fx) + mask[y0 * MASK_SIDE + x1] * fx;
        let bottom = mask[y1 * MASK_SIDE + x0] * (1.0 - fx) + mask[y1 * MASK_SIDE + x1] * fx;
        top * (1.0 - fy) + bottom * fy
    })
}

fn sample_axis(pixel: usize, size: usize) -> (usize, usize, f32) {
    let offset = ((pixel as f32 + 0.5) * MASK_SIDE as f32 / size as f32 - 0.5)
        .clamp(0.0, (MASK_SIDE - 1) as f32);
    let first = offset as usize;
    (first, (first + 1).min(MASK_SIDE - 1), offset.fract())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smooths_small_changes_preserves_clear_foreground_and_never_changes_rgb() {
        let first = smooth(&vec![0.4; 256 * 256], &[]).expect("first frame");
        let next = smooth(&vec![0.6; 256 * 256], &first).expect("next frame");
        assert!(first.iter().all(|&p| p == 99));
        assert!(next.iter().all(|&p| p == 133));
        assert!(
            smooth(&vec![1.0; 256 * 256], &first)
                .expect("foreground")
                .iter()
                .all(|&p| p == 255)
        );
        let frame = Frame::from_fn(1, 1, |_, _| [0.125, 0.75, 0.25, 0.5]);
        assert_eq!(
            apply(frame.clone(), &[1.0; MASK_PIXELS]).pixel(0, 0),
            frame.pixel(0, 0)
        );
        assert_eq!(
            apply(frame, &[0.0; MASK_PIXELS]).pixel(0, 0),
            [0.125, 0.75, 0.25, 0.0]
        );
        assert!(smooth(&[f32::NAN], &[]).is_err());
    }

    #[test]
    fn planar_input_puts_each_channel_in_its_own_plane() {
        let frame = Frame::from_fn(1, 1, |_, _| [0.0, 0.25, 1.0, 1.0]);
        let interleaved = model_input(&frame, ChannelOrder::Interleaved);
        let planar = model_input(&frame, ChannelOrder::Planar);
        let plane = 256 * 256;
        assert_eq!(planar.len(), 3 * plane);
        for channel in 0..3 {
            assert!(
                planar[channel * plane..(channel + 1) * plane]
                    .iter()
                    .all(|&value| value == interleaved[channel])
            );
        }
    }
}
