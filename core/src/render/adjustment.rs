use std::ops::Range;

pub fn adjustment_targets(adjustment_layer: usize, layer_count: usize) -> Range<usize> {
    0..adjustment_layer.min(layer_count)
}
