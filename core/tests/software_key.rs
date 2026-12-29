use framewell_core::model::ChromaKey;
use framewell_core::render::key::key_pixel;

const TOLERANCE: f32 = 1e-4;

fn white_key() -> ChromaKey {
    ChromaKey {
        color: [1.0, 1.0, 1.0],
        ..ChromaKey::default()
    }
}

fn assert_rgba(actual: [f32; 4], expected: [f32; 4]) {
    for (value, want) in actual.iter().zip(expected) {
        assert!(
            (value - want).abs() < TOLERANCE,
            "{actual:?} != {expected:?}"
        );
    }
}

#[test]
fn a_neutral_key_has_no_spill_so_saturated_opaque_pixels_keep_their_colour() {
    let key = white_key();
    assert_rgba(key_pixel([1.0, 0.0, 0.0, 1.0], &key), [1.0, 0.0, 0.0, 1.0]);
    assert_rgba(key_pixel([0.0, 0.0, 1.0, 1.0], &key), [0.0, 0.0, 1.0, 1.0]);
}
