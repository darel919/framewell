use crate::model::BlendMode;

pub fn composite(backdrop: [f32; 4], source: [f32; 4], mode: BlendMode, white: f32) -> [f32; 4] {
    let (backdrop_alpha, source_alpha) = (backdrop[3], source[3]);
    let alpha = source_alpha + backdrop_alpha * (1.0 - source_alpha);
    if alpha <= 0.0 {
        return [0.0; 4];
    }
    let color: [f32; 3] = std::array::from_fn(|channel| {
        let blended = blend_channel(mode, backdrop[channel], source[channel], white);
        let mixed = (1.0 - backdrop_alpha) * source[channel] + backdrop_alpha * blended;
        let kept = (1.0 - source_alpha) * backdrop_alpha * backdrop[channel];
        (source_alpha * mixed + kept) / alpha
    });
    [color[0], color[1], color[2], alpha]
}

pub fn adjust(backdrop: [f32; 4], adjusted: [f32; 4]) -> [f32; 4] {
    let [red, green, blue, alpha] = backdrop;
    if alpha <= 0.0 {
        return [0.0; 4];
    }
    let weight = adjusted[3].clamp(0.0, 1.0);
    [
        red + (adjusted[0] - red) * weight,
        green + (adjusted[1] - green) * weight,
        blue + (adjusted[2] - blue) * weight,
        alpha,
    ]
}

fn blend_channel(mode: BlendMode, backdrop: f32, source: f32, white: f32) -> f32 {
    match mode {
        BlendMode::Normal => source,
        BlendMode::Add => (backdrop + source).min(white),
        BlendMode::Multiply => backdrop * source / white,
        BlendMode::Screen => backdrop + source - backdrop * source / white,
        BlendMode::Overlay => overlay(backdrop, source, white),
    }
}

fn overlay(backdrop: f32, source: f32, white: f32) -> f32 {
    if backdrop <= 0.5 * white {
        2.0 * backdrop * source / white
    } else {
        let lifted = 2.0 * backdrop - white;
        source + lifted - source * lifted / white
    }
}
