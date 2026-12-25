use super::case::Rgba;
use framewell_core::model::BlendMode;

pub fn composite(backdrop: Rgba, source: Rgba, mode: BlendMode) -> Rgba {
    let (backdrop_alpha, source_alpha) = (backdrop[3], source[3]);
    let alpha = source_alpha + backdrop_alpha - source_alpha * backdrop_alpha;
    if alpha <= 0.0 {
        return [0.0; 4];
    }
    let channel = |index: usize| {
        let (cb, cs) = (backdrop[index], source[index]);
        let blended = blend(mode, cb, cs);
        (source_alpha * (1.0 - backdrop_alpha) * cs
            + (1.0 - source_alpha) * backdrop_alpha * cb
            + source_alpha * backdrop_alpha * blended)
            / alpha
    };
    [channel(0), channel(1), channel(2), alpha]
}

fn blend(mode: BlendMode, cb: f32, cs: f32) -> f32 {
    match mode {
        BlendMode::Normal => cs,
        BlendMode::Add => (cb + cs).min(1.0),
        BlendMode::Multiply => cb * cs,
        BlendMode::Screen => screen(cb, cs),
        BlendMode::Overlay if cb <= 0.5 => 2.0 * cb * cs,
        BlendMode::Overlay => screen(cs, 2.0 * cb - 1.0),
    }
}

fn screen(first: f32, second: f32) -> f32 {
    first + second - first * second
}

pub fn scaled_alpha(rgba: Rgba, opacity: f32) -> Rgba {
    [rgba[0], rgba[1], rgba[2], rgba[3] * opacity]
}

pub fn opaque(rgb: [f32; 3]) -> Rgba {
    [rgb[0], rgb[1], rgb[2], 1.0]
}

pub fn luma([red, green, blue]: [f32; 3]) -> f32 {
    0.299 * red + 0.587 * green + 0.114 * blue
}

pub fn saturate(rgb: [f32; 3], amount: f32) -> [f32; 3] {
    let gray = luma(rgb);
    rgb.map(|channel| gray + (channel - gray) * amount)
}

pub fn mix(from: [f32; 3], to: [f32; 3], amount: f32) -> [f32; 3] {
    std::array::from_fn(|index| from[index] + (to[index] - from[index]) * amount)
}
