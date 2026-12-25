//! Layer stack compositing, the CPU reference for the GPU compositor.
//!
//! Layers run bottom to top. Each layer's alpha is scaled by its opacity, then blended
//! over the result of the layers below it with its blend mode. A stack with no layers,
//! or with only transparent layers, produces transparent black.

use super::blend::{Rgba, TRANSPARENT, composite};
use crate::model::BlendMode;
use std::fmt;

#[derive(Debug, Clone, Copy)]
pub struct Layer<'a> {
    /// Straight RGBA pixels, row-major, `width * height` entries.
    pub pixels: &'a [Rgba],
    /// Scales the layer's alpha. Values outside [0, 1] are clamped.
    pub opacity: f32,
    pub blend: BlendMode,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompositeError {
    SizeMismatch {
        layer: usize,
        expected: usize,
        actual: usize,
    },
}

impl fmt::Display for CompositeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SizeMismatch {
                layer,
                expected,
                actual,
            } => write!(
                formatter,
                "layer {layer} has {actual} pixels, expected {expected}"
            ),
        }
    }
}

impl std::error::Error for CompositeError {}

/// Composites `layers` (bottom first) into `width * height` straight RGBA pixels.
pub fn composite_stack(
    width: usize,
    height: usize,
    layers: &[Layer<'_>],
) -> Result<Vec<Rgba>, CompositeError> {
    let expected = width * height;
    for (index, layer) in layers.iter().enumerate() {
        if layer.pixels.len() != expected {
            return Err(CompositeError::SizeMismatch {
                layer: index,
                expected,
                actual: layer.pixels.len(),
            });
        }
    }
    let mut result = vec![TRANSPARENT; expected];
    for layer in layers {
        let opacity = layer.opacity.clamp(0.0, 1.0);
        for (backdrop, source) in result.iter_mut().zip(layer.pixels) {
            let scaled = [source[0], source[1], source[2], source[3] * opacity];
            *backdrop = composite(layer.blend, *backdrop, scaled);
        }
    }
    Ok(result)
}

/// Convenience for a single fully opaque layer with normal blending.
pub fn opaque_layer(pixels: &[Rgba]) -> Layer<'_> {
    Layer {
        pixels,
        opacity: 1.0,
        blend: BlendMode::Normal,
    }
}
