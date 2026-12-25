use framewell_core::model::ChromaKey;
use framewell_core::render::key::key_pixel;

fn assert_close(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 1e-3, "{actual} != {expected}");
}

#[test]
fn green_screen_keys_background_out_and_keeps_subject_and_fringe() {
    let key = ChromaKey::default();

    let background = key_pixel([0.0, 1.0, 0.0, 1.0], &key);
    assert_close(background[3], 0.0);
    assert_close(background[1], 0.8);

    let subject = key_pixel([0.5, 0.5, 0.5, 1.0], &key);
    assert_close(subject[3], 1.0);
    assert_close(subject[1], 0.5);

    let edge = key_pixel([0.5, 0.5, 0.0, 1.0], &key);
    assert_close(edge[3], 0.6658);
    assert_close(edge[0], 0.5);
    assert_close(edge[1], 0.45);
    assert!(edge[3] > 0.0 && edge[3] < 1.0);
}

#[test]
fn zero_smoothness_gives_a_hard_matte_without_nan() {
    let key = ChromaKey {
        smoothness: 0.0,
        ..ChromaKey::default()
    };
    let background = key_pixel([0.0, 1.0, 0.0, 1.0], &key);
    let subject = key_pixel([0.5, 0.5, 0.5, 1.0], &key);
    assert!(background.iter().all(|channel| channel.is_finite()));
    assert_close(background[3], 0.0);
    assert_close(subject[3], 1.0);
}
