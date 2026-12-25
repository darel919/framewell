use super::blend::composite;
use super::frame::Frame;
use super::layer::{Layer, Output};
use super::shade::{Prepared, Shading, pixel};
use crate::render::grain::{GrainAtlas, frame_layers};

pub fn compose(layers: &[Layer<'_>], output: Output, grain: &GrainAtlas) -> Frame {
    let prepared: Vec<Prepared<'_>> = layers
        .iter()
        .map(|layer| Prepared::new(*layer, output))
        .collect();
    let grain_layers = frame_layers(output.time_us);
    let shading = Shading {
        output,
        grain,
        grain_layers: &grain_layers,
    };
    Frame::from_fn(output.width, output.height, |x, y| {
        prepared.iter().fold([0.0; 4], |backdrop, layer| {
            composite(backdrop, pixel(layer, &shading, x, y), layer.blend_mode())
        })
    })
}
