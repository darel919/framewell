use super::frame::{clip_lut, draw_layer, incoming, layer_for};
use super::source::FrameSource;
use crate::color::rec709::{eotf, oetf};
use crate::compositor::{
    ActiveTransition, Domain, Frame, InputWarnings, Output, composite_sampled_onto, progress_at,
};
use crate::model::{BlendMode, Clip, Transform, Us};
use crate::render::fault::stage::{BLURRED_BACKGROUND, TRANSITION};
use crate::render::keyframe_value;

const MAX_WORKING_HEIGHT: usize = 270;
const BLUR_FRACTION: f32 = 0.045;

pub(super) fn draw(
    clip: &Clip,
    background_source: &Frame,
    foreground_source: &Frame,
    output: Output,
    source: &dyn FrameSource,
    backdrop: &Frame,
    warnings: Option<&mut [InputWarnings]>,
) -> Result<(Frame, Vec<&'static str>), String> {
    if background_source.width() == 0 || background_source.height() == 0 {
        return Err("Blurred background source has no picture size".into());
    }
    let size = working_size(output.width, output.height)?;
    let lut = clip_lut(clip, source)?;
    let (background, mut applied) =
        blur_cover(clip, background_source, size, output, lut.as_ref())?;
    let (group, group_applied) = compose_group(
        clip,
        foreground_source,
        &background,
        output,
        lut.as_ref(),
        warnings,
    );
    applied.extend(group_applied);
    let frame = composite_sampled_onto(
        backdrop,
        &group,
        clip.blend_mode,
        output.blend_white() as f32,
    );
    Ok((frame, applied))
}

fn compose_group(
    clip: &Clip,
    foreground_source: &Frame,
    background: &Frame,
    output: Output,
    lut: Option<&crate::render::Lut3d>,
    warnings: Option<&mut [InputWarnings]>,
) -> (Frame, Vec<&'static str>) {
    let empty = transparent((output.width, output.height));
    let mut group = composite_sampled_onto(
        &empty,
        background,
        BlendMode::Normal,
        output.blend_white() as f32,
    );
    let foreground_clip = foreground_clip(clip);
    let foreground_layer = layer_for(foreground_source, &foreground_clip, lut, output.time_us);
    let (foreground, foreground_applied) = draw_layer(&group, foreground_layer, output, warnings);
    group = apply_group_opacity(foreground, clip, output.time_us);
    let mut applied = foreground_applied;
    if clip.transition_in.is_some() || clip.transition_out.is_some() {
        applied.push(TRANSITION);
    }
    applied.push(BLURRED_BACKGROUND);
    applied.sort_unstable();
    applied.dedup();
    (group, applied)
}

fn blur_cover(
    clip: &Clip,
    source: &Frame,
    size: (usize, usize),
    output: Output,
    lut: Option<&crate::render::Lut3d>,
) -> Result<(Frame, Vec<&'static str>), String> {
    let (width, height) = size;
    let mut background_clip = layer_clip(clip);
    background_clip.keyframes.clear();
    background_clip.transform = Transform {
        scale: cover_scale(source, width, height),
        ..Transform::default()
    };
    let background_output = Output {
        width,
        height,
        ..output
    };
    let background_layer = layer_for(source, &background_clip, lut, output.time_us);
    let (background, applied) = draw_layer(
        &transparent(size),
        background_layer,
        background_output,
        None,
    );
    Ok((blur(&background, output.domain)?, applied))
}

fn layer_clip(clip: &Clip) -> Clip {
    let mut layer = clip.clone();
    layer.background_matte = None;
    layer.transform.opacity = 1.0;
    layer.fade_in_us = 0;
    layer.fade_out_us = 0;
    layer.blend_mode = BlendMode::Normal;
    layer.transition_in = None;
    layer.transition_out = None;
    layer
}

fn foreground_clip(clip: &Clip) -> Clip {
    let mut foreground = layer_clip(clip);
    foreground.keyframes.retain(|name, _| name != "opacity");
    foreground
}

fn apply_group_opacity(frame: Frame, clip: &Clip, time_us: Us) -> Frame {
    let clip_time = time_us - clip.start_us;
    let opacity = clip
        .keyframes
        .get("opacity")
        .map_or(clip.transform.opacity, |keys| {
            keyframe_value(keys, clip_time, clip.transform.opacity)
        });
    let fade = crate::compositor::fade_gain(clip, time_us);
    let transitions = [incoming(clip, time_us), outgoing_transition(clip, time_us)];
    Frame::from_fn(frame.width(), frame.height(), |x, y| {
        let [red, green, blue, alpha] = frame.pixel(x, y);
        let mut color = [red, green, blue];
        let mut alpha = alpha * opacity * fade;
        let coordinate_x = (x as f32 + 0.5) / frame.width() as f32;
        for transition in transitions.into_iter().flatten() {
            (color, alpha) = transition.apply(color, alpha, coordinate_x);
        }
        [color[0], color[1], color[2], alpha]
    })
}

fn outgoing_transition(clip: &Clip, time_us: Us) -> Option<ActiveTransition> {
    clip.transition_out
        .as_ref()
        .map(|transition| ActiveTransition {
            kind: transition.kind,
            progress: progress_at(Some(transition.duration_us), clip.end_us() - time_us),
        })
}

fn transparent((width, height): (usize, usize)) -> Frame {
    Frame::from_fn(width, height, |_, _| [0.0; 4])
}

pub(super) fn working_size(width: usize, height: usize) -> Result<(usize, usize), String> {
    if width == 0 || height == 0 {
        return Err("Blurred background has no picture size".into());
    }
    let scale = (MAX_WORKING_HEIGHT as f64 / height as f64).min(1.0);
    Ok((
        (width as f64 * scale).round().max(1.0) as usize,
        (height as f64 * scale).round().max(1.0) as usize,
    ))
}

pub(super) fn cover_scale(source: &Frame, width: usize, height: usize) -> f32 {
    let input_aspect = source.width() as f32 / source.height() as f32;
    let output_aspect = width as f32 / height as f32;
    (input_aspect / output_aspect).max(output_aspect / input_aspect)
}

pub(super) fn blur(frame: &Frame, domain: Domain) -> Result<Frame, String> {
    if frame.width() == 0 || frame.height() == 0 {
        return Err("Blurred background has no picture size".into());
    }
    let sigma = (frame.height() as f32 * BLUR_FRACTION).max(1.0);
    let kernel = gaussian_kernel(sigma);
    let linear = Frame::from_fn(frame.width(), frame.height(), |x, y| {
        let [red, green, blue, alpha] = frame.pixel(x, y);
        let rgb = [red, green, blue].map(|channel| decode(channel, domain));
        [rgb[0] * alpha, rgb[1] * alpha, rgb[2] * alpha, alpha]
    });
    let horizontal = Frame::from_fn(frame.width(), frame.height(), |x, y| {
        filter(&linear, x, y, &kernel, true)
    });
    let vertical = Frame::from_fn(frame.width(), frame.height(), |x, y| {
        filter(&horizontal, x, y, &kernel, false)
    });
    Ok(Frame::from_fn(frame.width(), frame.height(), |x, y| {
        let [red, green, blue, alpha] = vertical.pixel(x, y);
        if alpha <= 0.0 {
            return [0.0; 4];
        }
        [
            encode(red / alpha, domain),
            encode(green / alpha, domain),
            encode(blue / alpha, domain),
            alpha,
        ]
    }))
}

fn gaussian_kernel(sigma: f32) -> Vec<f32> {
    let radius = (sigma * 3.0).ceil() as isize;
    let mut values = (-radius..=radius)
        .map(|offset| (-(offset * offset) as f32 / (2.0 * sigma * sigma)).exp())
        .collect::<Vec<_>>();
    let total: f32 = values.iter().sum();
    values.iter_mut().for_each(|weight| *weight /= total);
    values
}

fn filter(frame: &Frame, x: usize, y: usize, kernel: &[f32], horizontal: bool) -> [f32; 4] {
    let radius = (kernel.len() / 2) as isize;
    let mut total = [0.0; 4];
    for (index, weight) in kernel.iter().copied().enumerate() {
        let offset = index as isize - radius;
        let column = if horizontal {
            (x as isize + offset).clamp(0, frame.width() as isize - 1) as usize
        } else {
            x
        };
        let row = if horizontal {
            y
        } else {
            (y as isize + offset).clamp(0, frame.height() as isize - 1) as usize
        };
        let pixel = frame.pixel(column, row);
        for channel in 0..4 {
            total[channel] += pixel[channel] * weight;
        }
    }
    total
}

fn decode(value: f32, domain: Domain) -> f32 {
    match domain {
        Domain::Display => eotf(f64::from(value)) as f32,
        Domain::Mastered(_) => value,
    }
}

fn encode(value: f32, domain: Domain) -> f32 {
    match domain {
        Domain::Display => oetf(f64::from(value)) as f32,
        Domain::Mastered(_) => value,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::master::Master;
    use crate::model::Media;

    struct EmptySource;

    impl FrameSource for EmptySource {
        fn frame(&self, _media: &Media, _source_time_us: Us) -> Result<Frame, String> {
            Err("Frame decoding was not expected".into())
        }

        fn lut(&self, _path: &str) -> Result<crate::render::Lut3d, String> {
            Err("LUT loading was not expected".into())
        }
    }

    #[test]
    fn working_size_caps_large_frames_without_changing_aspect() {
        assert_eq!(working_size(3840, 2160), Ok((480, 270)));
        assert_eq!(working_size(640, 360), Ok((480, 270)));
    }

    #[test]
    fn mastered_blur_preserves_values_above_diffuse_white() {
        let frame = Frame::from_fn(3, 3, |_, _| [2.5, 1.75, 1.25, 1.0]);
        let blurred = blur(&frame, Domain::Mastered(Master::Pq)).unwrap();
        let pixel = blurred.pixel(1, 1);

        assert!((pixel[0] - 2.5).abs() < 1e-5);
        assert!((pixel[1] - 1.75).abs() < 1e-5);
        assert!((pixel[2] - 1.25).abs() < 1e-5);
    }

    #[test]
    fn blur_filters_display_values_in_linear_light() {
        let frame = Frame::from_fn(3, 1, |x, _| {
            let value = if x == 1 { 1.0 } else { 0.0 };
            [value, value, value, 1.0]
        });
        let blurred = blur(&frame, Domain::Display).unwrap();
        let linear_center = eotf(f64::from(blurred.pixel(1, 0)[0]));

        assert!(linear_center > 0.0 && linear_center < 1.0);
    }

    #[test]
    fn alpha_blur_does_not_pull_colour_from_transparent_pixels() {
        let frame = Frame::from_fn(3, 1, |x, _| match x {
            0 => [0.0, 0.0, 1.0, 0.0],
            _ => [0.7, 0.2, 0.1, 1.0],
        });
        let blurred = blur(&frame, Domain::Display).unwrap();
        let pixel = blurred.pixel(0, 0);

        assert!(pixel[3] > 0.0);
        assert!(pixel[0] > pixel[2]);
    }

    #[test]
    fn group_opacity_applies_a_cross_dissolve_only_once() {
        let clip = Clip {
            start_us: 100,
            duration_us: 500,
            transform: Transform {
                opacity: 0.5,
                ..Transform::default()
            },
            transition_in: Some(crate::model::Transition {
                kind: crate::model::TransitionKind::CrossDissolve,
                duration_us: 100,
                ..crate::model::Transition::default()
            }),
            ..Clip::default()
        };
        let frame = Frame::from_fn(1, 1, |_, _| [0.8, 0.4, 0.2, 1.0]);

        let group = apply_group_opacity(frame, &clip, 150);

        assert!((group.pixel(0, 0)[3] - 0.25).abs() < 1e-6);
    }

    #[test]
    fn blurred_mode_fills_the_frame_and_keeps_the_centered_foreground_sharp() {
        let clip = Clip {
            id: "clip".into(),
            blurred_background: true,
            ..Clip::default()
        };
        let source_frame = Frame::from_fn(4, 4, |x, y| {
            if (x, y) == (1, 1) {
                [1.0, 0.0, 0.0, 1.0]
            } else {
                [0.0, 0.0, 1.0, 1.0]
            }
        });
        let output = Output {
            width: 8,
            height: 4,
            time_us: 0,
            domain: Domain::Display,
            graphics_white_nits: 203,
        };
        let backdrop = transparent((8, 4));

        let (frame, stages) = draw(
            &clip,
            &source_frame,
            &source_frame,
            output,
            &EmptySource,
            &backdrop,
            None,
        )
        .expect("blurred frame renders");

        assert!(stages.contains(&BLURRED_BACKGROUND));
        assert!((frame.pixel(0, 1)[3] - 1.0).abs() < 1e-5);
        assert_eq!(frame.pixel(3, 1), [1.0, 0.0, 0.0, 1.0]);
        assert!(frame.pixel(0, 1)[0] < frame.pixel(3, 1)[0]);
    }
}
