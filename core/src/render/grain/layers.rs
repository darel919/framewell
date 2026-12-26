use super::TILE;
use super::random::SplitMix64;

const LAYERS: usize = 3;
const FIELDS_PER_LAYER: usize = 3;
const LAYER_VALUES: usize = LAYERS * FIELDS_PER_LAYER;
const UNIT_BITS: u32 = 24;
const UNIT_SHIFT: u32 = u64::BITS - UNIT_BITS;

pub fn frame_layers(presentation_time_us: i64) -> [f32; LAYER_VALUES] {
    let mut draws = SplitMix64::new(presentation_time_us as u64);
    let mut values = [0.0; LAYER_VALUES];
    for (index, value) in values.iter_mut().enumerate() {
        let draw = draws.next_u64();
        *value = match index % FIELDS_PER_LAYER {
            0 | 1 => unit(draw) * TILE as f32,
            _ => (draw & 1) as f32,
        };
    }
    values
}

fn unit(draw: u64) -> f32 {
    (draw >> UNIT_SHIFT) as f32 / (1_u32 << UNIT_BITS) as f32
}
