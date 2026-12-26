use crate::render::grain::{GrainAtlas, LEVELS, TILE};
use crate::render::plan::grain::GrainPlan;

const LEVEL_STEPS: f32 = (LEVELS - 1) as f32;
const TILE_SIZE: f32 = TILE as f32;
const STRENGTH_GAIN: f32 = 4.0;

pub fn apply_grain(
    color: [f32; 3],
    pixel: [f32; 2],
    plan: &GrainPlan,
    layers: &[f32],
    atlas: &GrainAtlas,
) -> [f32; 3] {
    let texel_pixel = pixel.map(|value| value / plan.pixels_per_texel);
    let fields: [f32; 3] = std::array::from_fn(|dye| {
        dye_field(
            texel_pixel,
            dye_offsets(layers, dye),
            color[dye],
            dye,
            atlas,
        )
    });
    let monochrome = (fields[0] + fields[1] + fields[2]) / 3.0_f32.sqrt();
    let chroma = plan.chroma;
    let normalizer = 1.0 / ((1.0 - chroma).powi(2) + chroma * chroma).sqrt();
    std::array::from_fn(|dye| {
        let blended = monochrome + chroma * (fields[dye] - monochrome);
        let field = blended * normalizer;
        let lift = plan.strength * STRENGTH_GAIN * color[dye] * (1.0 - color[dye]) * field;
        (color[dye] + lift).clamp(0.0, 1.0)
    })
}

fn dye_offsets(layers: &[f32], dye: usize) -> [f32; 3] {
    std::array::from_fn(|index| layers[dye * 3 + index])
}

fn dye_field(
    pixel: [f32; 2],
    offsets: [f32; 3],
    density: f32,
    dye: usize,
    atlas: &GrainAtlas,
) -> f32 {
    let [x_offset, y_offset, flip] = offsets;
    let sign = 1.0 - 2.0 * flip;
    let tile = [
        (pixel[0] * sign + x_offset).rem_euclid(TILE_SIZE),
        (pixel[1] * sign + y_offset).rem_euclid(TILE_SIZE),
    ];
    let position = density.clamp(0.0, 1.0) * LEVEL_STEPS;
    let low = position.floor().min(LEVEL_STEPS - 1.0);
    let lower = band(atlas, tile, low, dye);
    let upper = band(atlas, tile, low + 1.0, dye);
    lower + (position - low) * (upper - lower)
}

fn band(atlas: &GrainAtlas, tile: [f32; 2], level: f32, dye: usize) -> f32 {
    let x = (tile[0] as usize).min(TILE - 1);
    let y = (tile[1] as usize).min(TILE - 1);
    atlas.fluctuation(level as usize, x, y, dye)
}
