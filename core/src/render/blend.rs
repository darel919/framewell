//! Blend equations for layered video, the CPU reference for the GPU compositor.
//!
//! Colours are straight (not premultiplied), gamma-encoded, in [0, 1].
//! With backdrop colour `cb` and alpha `ab`, source colour `cs` and alpha `as`:
//!
//! ```text
//! ar  = as + ab - as*ab
//! Cr' = (1 - ab)*as*Cs + (1 - as)*ab*Cb + as*ab*B(Cb, Cs)
//! Cr  = Cr' / ar
//! ```
//!
//! See `docs/rendering.md` for the derivation and the properties these satisfy.

use crate::model::BlendMode;

/// Straight RGBA, each channel in [0, 1].
pub type Rgba = [f32; 4];

pub const TRANSPARENT: Rgba = [0.0; 4];

/// `B(cb, cs)` for one channel.
pub fn blend_channel(mode: BlendMode, cb: f32, cs: f32) -> f32 {
    match mode {
        BlendMode::Normal => cs,
        BlendMode::Add => (cb + cs).min(1.0),
        BlendMode::Multiply => cb * cs,
        BlendMode::Screen => cb + cs - cb * cs,
        BlendMode::Overlay => {
            if cb <= 0.5 {
                2.0 * cb * cs
            } else {
                1.0 - 2.0 * (1.0 - cb) * (1.0 - cs)
            }
        }
    }
}

/// Composites one straight-alpha source over one straight-alpha backdrop.
pub fn composite(mode: BlendMode, backdrop: Rgba, source: Rgba) -> Rgba {
    let ab = backdrop[3].clamp(0.0, 1.0);
    let alpha_s = source[3].clamp(0.0, 1.0);
    let ar = alpha_s + ab - alpha_s * ab;
    if ar <= 0.0 {
        return TRANSPARENT;
    }
    let channel = |index: usize| {
        let cb = backdrop[index];
        let cs = source[index];
        let premultiplied = (1.0 - ab) * alpha_s * cs
            + (1.0 - alpha_s) * ab * cb
            + alpha_s * ab * blend_channel(mode, cb, cs);
        (premultiplied / ar).clamp(0.0, 1.0)
    };
    [channel(0), channel(1), channel(2), ar]
}
