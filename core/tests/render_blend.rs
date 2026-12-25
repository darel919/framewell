use framewell_core::model::BlendMode;
use framewell_core::render::blend::{Rgba, blend_channel, composite};

const MODES: [BlendMode; 5] = [
    BlendMode::Normal,
    BlendMode::Add,
    BlendMode::Multiply,
    BlendMode::Screen,
    BlendMode::Overlay,
];
const EPS: f32 = 1e-5;

fn assert_close(expected: f32, actual: f32, label: &str) {
    assert!(
        (expected - actual).abs() <= EPS,
        "{label}: expected {expected}, got {actual}"
    );
}

fn assert_rgba(expected: Rgba, actual: Rgba, label: &str) {
    for index in 0..4 {
        assert_close(expected[index], actual[index], &format!("{label}[{index}]"));
    }
}

/// A small deterministic sample grid, so the test needs no RNG crate.
fn samples() -> impl Iterator<Item = (Rgba, Rgba)> {
    let steps = [0.0_f32, 0.25, 0.5, 0.75, 1.0];
    steps.into_iter().flat_map(move |a| {
        steps.into_iter().flat_map(move |b| {
            steps.into_iter().flat_map(move |c| {
                steps
                    .into_iter()
                    .map(move |d| ([a, b, c, 1.0 - d], [d, c, b, a]))
            })
        })
    })
}

#[test]
fn normal_is_porter_duff_over() {
    for (backdrop, source) in samples() {
        let ar = source[3] + backdrop[3] - source[3] * backdrop[3];
        let actual = composite(BlendMode::Normal, backdrop, source);
        if ar > 0.0 {
            for index in 0..3 {
                let over = (source[index] * source[3]
                    + backdrop[index] * backdrop[3] * (1.0 - source[3]))
                    / ar;
                assert_close(over, actual[index], "over");
            }
        }
        assert_close(ar, actual[3], "alpha");
    }
}

#[test]
fn every_mode_is_normal_when_nothing_is_beneath() {
    let source = [0.3, 0.6, 0.9, 0.8];
    let beneath = [0.5, 0.5, 0.5, 0.0];
    let normal = composite(BlendMode::Normal, beneath, source);
    for mode in MODES {
        assert_rgba(normal, composite(mode, beneath, source), "nothing beneath");
    }
}

#[test]
fn zero_source_alpha_leaves_the_backdrop_unchanged() {
    let backdrop = [0.2, 0.4, 0.8, 0.75];
    let source = [0.9, 0.1, 0.5, 0.0];
    for mode in MODES {
        assert_rgba(
            backdrop,
            composite(mode, backdrop, source),
            "transparent source",
        );
    }
}

#[test]
fn opaque_layers_give_the_mode_result() {
    let backdrop = [0.2, 0.6, 0.8, 1.0];
    let source = [0.7, 0.3, 0.4, 1.0];
    for mode in MODES {
        let out = composite(mode, backdrop, source);
        for index in 0..3 {
            assert_close(
                blend_channel(mode, backdrop[index], source[index]),
                out[index],
                "opaque",
            );
        }
        assert_close(1.0, out[3], "opaque alpha");
    }
}

#[test]
fn half_opacity_mixes_backdrop_and_mode_result_linearly() {
    let backdrop = [0.2, 0.6, 0.8, 1.0];
    let source = [0.7, 0.3, 0.4, 0.5];
    for mode in MODES {
        let out = composite(mode, backdrop, source);
        for index in 0..3 {
            let expected =
                0.5 * backdrop[index] + 0.5 * blend_channel(mode, backdrop[index], source[index]);
            assert_close(expected, out[index], "half opacity");
        }
    }
}

#[test]
fn known_values_match_the_table() {
    assert_close(
        0.25,
        blend_channel(BlendMode::Multiply, 0.5, 0.5),
        "multiply",
    );
    assert_close(0.75, blend_channel(BlendMode::Screen, 0.5, 0.5), "screen");
    assert_close(1.0, blend_channel(BlendMode::Add, 0.7, 0.6), "add clamps");
    assert_close(
        0.25,
        blend_channel(BlendMode::Overlay, 0.25, 0.5),
        "overlay dark",
    );
    assert_close(
        0.75,
        blend_channel(BlendMode::Overlay, 0.75, 0.5),
        "overlay light",
    );
}

#[test]
fn empty_result_is_transparent_black() {
    let out = composite(BlendMode::Add, [1.0, 1.0, 1.0, 0.0], [1.0, 1.0, 1.0, 0.0]);
    assert_rgba([0.0; 4], out, "empty");
}

#[test]
fn outputs_stay_in_unit_range() {
    for (backdrop, source) in samples() {
        for mode in MODES {
            let out = composite(mode, backdrop, source);
            for value in out {
                assert!((0.0..=1.0).contains(&value), "{mode:?} produced {value}");
            }
        }
    }
}
