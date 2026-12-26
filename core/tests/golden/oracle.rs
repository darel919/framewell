use super::case::Rgba;
use framewell_core::model::BlendMode;

pub fn composite(backdrop: Rgba, source: Rgba, mode: BlendMode) -> Rgba {
    let (alpha_backdrop, alpha_source) = (backdrop[3], source[3]);
    let alpha_result = alpha_source + alpha_backdrop * (1.0 - alpha_source);
    if alpha_result <= 0.0 {
        return [0.0; 4];
    }
    let share = alpha_source / alpha_result;
    let channel = |index: usize| {
        let (cb, cs) = (backdrop[index], source[index]);
        let blended = separable(mode, cb, cs);
        let source_side = (1.0 - alpha_backdrop) * cs + alpha_backdrop * blended;
        (1.0 - share) * cb + share * source_side
    };
    [channel(0), channel(1), channel(2), alpha_result]
}

fn separable(mode: BlendMode, backdrop: f32, source: f32) -> f32 {
    match mode {
        BlendMode::Normal => source,
        BlendMode::Multiply => multiply(backdrop, source),
        BlendMode::Screen => screen(backdrop, source),
        BlendMode::Overlay => hard_light(source, backdrop),
        BlendMode::Add => (backdrop + source).min(1.0),
    }
}

fn multiply(backdrop: f32, source: f32) -> f32 {
    backdrop * source
}

fn screen(backdrop: f32, source: f32) -> f32 {
    backdrop + source - backdrop * source
}

fn hard_light(base: f32, blend: f32) -> f32 {
    if blend <= 0.5 {
        multiply(base, 2.0 * blend)
    } else {
        screen(base, 2.0 * blend - 1.0)
    }
}

pub fn scaled_alpha(rgba: Rgba, opacity: f32) -> Rgba {
    [rgba[0], rgba[1], rgba[2], rgba[3] * opacity]
}

pub fn opaque(rgb: [f32; 3]) -> Rgba {
    [rgb[0], rgb[1], rgb[2], 1.0]
}

pub fn luma([red, green, blue]: [f32; 3]) -> f32 {
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

pub fn saturate(rgb: [f32; 3], amount: f32) -> [f32; 3] {
    let gray = luma(rgb);
    rgb.map(|channel| gray + (channel - gray) * amount)
}

pub fn mix(from: [f32; 3], to: [f32; 3], amount: f32) -> [f32; 3] {
    std::array::from_fn(|index| from[index] + (to[index] - from[index]) * amount)
}
