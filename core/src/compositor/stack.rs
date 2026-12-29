use super::blend::{adjust, composite};
use super::frame::Frame;
use super::layer::{Layer, Output};
use super::sample::sample;
use super::shade::{Prepared, Shading, diagnostic_pixel, pixel};
use super::signal::InputWarnings;
use crate::model::BlendMode;
use crate::render::grain::{GrainAtlas, frame_layers};

pub fn compose(layers: &[Layer<'_>], output: Output, grain: &GrainAtlas) -> Frame {
    stack(|_, _| [0.0; 4], layers, output, grain, pixel).0
}

pub fn compose_onto(
    backdrop: &Frame,
    layers: &[Layer<'_>],
    output: Output,
    grain: &GrainAtlas,
) -> Frame {
    stack(|x, y| backdrop.pixel(x, y), layers, output, grain, pixel).0
}

pub fn compose_onto_reporting(
    backdrop: &Frame,
    layer: Layer<'_>,
    output: Output,
    grain: &GrainAtlas,
) -> (Frame, Vec<&'static str>) {
    let (frame, mut applied) = stack(|x, y| backdrop.pixel(x, y), &[layer], output, grain, pixel);
    (frame, applied.pop().unwrap_or_default())
}

pub(crate) fn composite_sampled_onto(
    backdrop: &Frame,
    source: &Frame,
    mode: BlendMode,
    white: f32,
) -> Frame {
    Frame::from_fn(backdrop.width(), backdrop.height(), |x, y| {
        let uv = [
            (x as f32 + 0.5) / backdrop.width() as f32,
            1.0 - (y as f32 + 0.5) / backdrop.height() as f32,
        ];
        composite(backdrop.pixel(x, y), sample(source, uv), mode, white)
    })
}

pub(crate) fn compose_for_diagnostics(
    backdrop: &Frame,
    layer: Layer<'_>,
    output: Output,
    grain: &GrainAtlas,
    warnings: &mut [InputWarnings],
) -> (Frame, Vec<&'static str>) {
    let (frame, mut applied) = stack(
        |x, y| backdrop.pixel(x, y),
        &[layer],
        output,
        grain,
        |layer, shading, x, y| match warnings.get_mut(y * output.width + x) {
            Some(warnings) => diagnostic_pixel(layer, shading, x, y, warnings),
            None => pixel(layer, shading, x, y),
        },
    );
    (frame, applied.pop().unwrap_or_default())
}

fn stack(
    start: impl Fn(usize, usize) -> [f32; 4],
    layers: &[Layer<'_>],
    output: Output,
    grain: &GrainAtlas,
    mut shade: impl FnMut(&Prepared<'_>, &Shading<'_>, usize, usize) -> [f32; 4],
) -> (Frame, Vec<Vec<&'static str>>) {
    let prepared: Vec<Prepared<'_>> = layers
        .iter()
        .map(|layer| Prepared::new(*layer, output))
        .collect();
    let applied: Vec<Vec<&'static str>> = prepared.iter().map(Prepared::applied_stages).collect();
    let grain_layers = frame_layers(output.time_us);
    let shading = Shading {
        output,
        grain,
        grain_layers: &grain_layers,
    };
    let white = output.blend_white() as f32;
    let frame = Frame::from_fn(output.width, output.height, |x, y| {
        prepared.iter().fold(start(x, y), |backdrop, layer| {
            let shaded = shade(layer, &shading, x, y);
            if layer.is_adjustment() {
                adjust(backdrop, shaded)
            } else {
                composite(backdrop, shaded, layer.blend_mode(), white)
            }
        })
    });
    (frame, applied)
}
