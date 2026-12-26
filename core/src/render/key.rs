use crate::model::ChromaKey;

const MIN_SMOOTHNESS: f32 = 0.0001;

pub fn key_pixel(rgba: [f32; 4], key: &ChromaKey) -> [f32; 4] {
    let rgba = rgba.map(finite_or_zero);
    let rgb = [rgba[0], rgba[1], rgba[2]];
    let [red, green, blue] = suppress_spill(rgb, key);
    [red, green, blue, rgba[3] * key_alpha(rgb, key)]
}

fn finite_or_zero(value: f32) -> f32 {
    if value.is_finite() { value } else { 0.0 }
}

pub fn key_alpha(rgb: [f32; 3], key: &ChromaKey) -> f32 {
    let distance = chroma_distance(rgb, key.color);
    let smoothness = key.smoothness.max(MIN_SMOOTHNESS);
    ((distance - key.similarity) / smoothness).clamp(0.0, 1.0)
}

pub fn suppress_spill(rgb: [f32; 3], key: &ChromaKey) -> [f32; 3] {
    let peak = key.color.into_iter().fold(f32::NEG_INFINITY, f32::max);
    let mask = key
        .color
        .map(|channel| if channel >= 0.999 * peak { 1.0 } else { 0.0 });
    let others = mask.map(|weight| 1.0 - weight);
    if !others.contains(&1.0) {
        return rgb;
    }
    let dominant = weighted_mean(rgb, mask);
    let average = weighted_mean(rgb, others);
    let limited = dominant.min(dominant + key.spill * (average - dominant));
    std::array::from_fn(|index| rgb[index] + mask[index] * (limited - dominant))
}

fn weighted_mean(rgb: [f32; 3], weights: [f32; 3]) -> f32 {
    let total: f32 = weights.iter().sum();
    let sum: f32 = rgb
        .iter()
        .zip(weights)
        .map(|(channel, weight)| channel * weight)
        .sum();
    sum / total.max(1.0)
}

fn chroma_distance(first: [f32; 3], second: [f32; 3]) -> f32 {
    let [first_cb, first_cr] = chroma(first);
    let [second_cb, second_cr] = chroma(second);
    ((first_cb - second_cb).powi(2) + (first_cr - second_cr).powi(2)).sqrt()
}

fn chroma([red, green, blue]: [f32; 3]) -> [f32; 2] {
    let luma = 0.2126 * red + 0.7152 * green + 0.0722 * blue;
    [(blue - luma) / 1.8556, (red - luma) / 1.5748]
}
