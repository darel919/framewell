use framewell_core::render::grain::frame_layers;

#[test]
fn frame_layers_reproduce_the_shipped_draw_sequence_from_time_zero() {
    let layers = frame_layers(0);
    assert_eq!(layers[0], 226.127_56);
    assert_eq!(layers[1], 110.471_16);
    assert_eq!(layers[2], 1.0);
}
