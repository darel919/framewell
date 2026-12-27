use framewell_core::compositor::{
    ActiveTransition, Domain, Frame, Layer, Output, compose, compose_onto,
};
use framewell_core::model::{Clip, ClipKind, Transform, TransitionKind};
use framewell_core::render::grain::GrainAtlas;
use std::sync::OnceLock;

fn atlas() -> &'static GrainAtlas {
    static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
    ATLAS.get_or_init(GrainAtlas::generate)
}

fn solid(width: usize, height: usize, rgba: [f32; 4]) -> Frame {
    Frame::new(width, height, vec![rgba; width * height]).expect("non-empty frame")
}

fn render(layers: &[Layer<'_>], width: usize, height: usize) -> Frame {
    let output = Output {
        width,
        height,
        time_us: 0,
        domain: Domain::Display,
        graphics_white_nits: framewell_core::model::DEFAULT_GRAPHICS_WHITE_NITS,
    };
    compose(layers, output, atlas())
}

fn assert_pixel(actual: [f32; 4], expected: [f32; 4]) {
    for (value, want) in actual.iter().zip(expected) {
        assert!((*value - want).abs() < 1e-5, "{actual:?} != {expected:?}");
    }
}

#[test]
fn top_layer_mixes_by_its_opacity_over_the_layer_beneath() {
    let bottom = solid(1, 1, [0.2, 0.2, 0.2, 1.0]);
    let top = solid(1, 1, [0.8, 0.8, 0.8, 1.0]);
    let bottom_clip = Clip::default();
    let top_clip = Clip {
        transform: Transform {
            opacity: 0.5,
            ..Transform::default()
        },
        ..Clip::default()
    };
    let layers = [
        Layer {
            source: &bottom,
            clip: &bottom_clip,
            lut: None,
            transition: None,
        },
        Layer {
            source: &top,
            clip: &top_clip,
            lut: None,
            transition: None,
        },
    ];
    assert_pixel(render(&layers, 1, 1).pixel(0, 0), [0.5, 0.5, 0.5, 1.0]);
}

#[test]
fn adjustment_changes_straight_rgb_and_preserves_the_backdrop_alpha() {
    let backdrop = Frame::new(2, 1, vec![[0.8, 0.6, 0.4, 0.25], [0.0; 4]]).expect("backdrop");
    let mut clip = Clip {
        kind: ClipKind::Adjustment,
        ..Clip::default()
    };
    clip.transform.opacity = 0.5;
    clip.color.gain = [0.5; 3];
    let output = Output {
        width: 2,
        height: 1,
        time_us: 0,
        domain: Domain::Display,
        graphics_white_nits: framewell_core::model::DEFAULT_GRAPHICS_WHITE_NITS,
    };
    let layer = Layer {
        source: &backdrop,
        clip: &clip,
        lut: None,
        transition: None,
    };
    let frame = compose_onto(&backdrop, &[layer], output, atlas());
    assert_pixel(frame.pixel(0, 0), [0.6, 0.45, 0.3, 0.25]);
    assert_eq!(frame.pixel(1, 0), [0.0; 4]);
}

#[test]
fn fade_from_black_scales_color_and_dissolve_scales_alpha() {
    let source = solid(1, 1, [0.8, 0.8, 0.8, 1.0]);
    let clip = Clip::default();
    let fade = ActiveTransition {
        kind: TransitionKind::FadeFromBlack,
        progress: 0.5,
    };
    let dissolve = ActiveTransition {
        kind: TransitionKind::CrossDissolve,
        progress: 0.5,
    };
    let faded = [Layer {
        source: &source,
        clip: &clip,
        lut: None,
        transition: Some(fade),
    }];
    let dissolved = [Layer {
        source: &source,
        clip: &clip,
        lut: None,
        transition: Some(dissolve),
    }];
    assert_pixel(render(&faded, 1, 1).pixel(0, 0), [0.4, 0.4, 0.4, 1.0]);
    assert_pixel(render(&dissolved, 1, 1).pixel(0, 0), [0.8, 0.8, 0.8, 0.5]);
}

#[test]
fn wipe_reveals_only_the_pixels_left_of_its_edge() {
    let source = solid(2, 1, [0.6, 0.6, 0.6, 1.0]);
    let clip = Clip::default();
    let wipe = ActiveTransition {
        kind: TransitionKind::Wipe,
        progress: 0.5,
    };
    let layers = [Layer {
        source: &source,
        clip: &clip,
        lut: None,
        transition: Some(wipe),
    }];
    let rendered = render(&layers, 2, 1);
    assert_pixel(rendered.pixel(0, 0), [0.6, 0.6, 0.6, 1.0]);
    assert_pixel(rendered.pixel(1, 0), [0.0, 0.0, 0.0, 0.0]);
}

#[test]
fn crop_hides_the_cropped_side_of_the_source() {
    let source = solid(2, 1, [0.6, 0.6, 0.6, 1.0]);
    let clip = Clip {
        transform: Transform {
            crop_right: 0.5,
            ..Transform::default()
        },
        ..Clip::default()
    };
    let layers = [Layer {
        source: &source,
        clip: &clip,
        lut: None,
        transition: None,
    }];
    let rendered = render(&layers, 2, 1);
    assert_pixel(rendered.pixel(0, 0), [0.6, 0.6, 0.6, 1.0]);
    assert_pixel(rendered.pixel(1, 0), [0.0, 0.0, 0.0, 0.0]);
}
