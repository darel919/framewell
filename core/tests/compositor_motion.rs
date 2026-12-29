use framewell_core::compositor::{Domain, Frame, Layer, Output, compose};
use framewell_core::model::{Clip, Keyframe};
use framewell_core::render::grain::GrainAtlas;
use std::collections::BTreeMap;
use std::sync::OnceLock;

const SECOND: i64 = 1_000_000;

fn atlas() -> &'static GrainAtlas {
    static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
    ATLAS.get_or_init(GrainAtlas::generate)
}

fn linear(time_us: i64, value: f32) -> Keyframe {
    Keyframe {
        time_us,
        value,
        out_x: 1.0 / 3.0,
        out_y: 1.0 / 3.0,
        in_x: 2.0 / 3.0,
        in_y: 2.0 / 3.0,
        ..Keyframe::default()
    }
}

#[test]
fn keyframed_opacity_is_sampled_at_the_clip_local_time() {
    let clip = Clip {
        start_us: 2 * SECOND,
        duration_us: SECOND,
        keyframes: BTreeMap::from([(
            "opacity".to_string(),
            vec![linear(0, 0.0), linear(SECOND, 1.0)],
        )]),
        ..Clip::default()
    };
    let source = Frame::new(1, 1, vec![[0.5, 0.5, 0.5, 1.0]]).expect("one pixel frame");
    let layers = [Layer {
        source: &source,
        clip: &clip,
        lut: None,
        transition: None,
    }];
    let output = Output {
        width: 1,
        height: 1,
        time_us: 2 * SECOND + SECOND / 4,
        domain: Domain::Display,
        graphics_white_nits: framewell_core::model::DEFAULT_GRAPHICS_WHITE_NITS,
    };
    let [red, green, blue, alpha] = compose(&layers, output, atlas()).pixel(0, 0);
    for channel in [red, green, blue] {
        assert!((channel - 0.5).abs() < 1e-5, "colour is {channel}");
    }
    assert!((alpha - 0.25).abs() < 1e-5, "alpha is {alpha}");
}
