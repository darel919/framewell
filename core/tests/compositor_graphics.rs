use framewell_core::color::master::Master;
use framewell_core::compositor::{Domain, Frame, Layer, Output, compose, compose_onto};
use framewell_core::model::{Clip, ClipKind, DEFAULT_GRAPHICS_WHITE_NITS, SourceProfile};
use framewell_core::render::grain::GrainAtlas;
use std::sync::OnceLock;

const WORKING_NITS: f32 = 1000.0;

fn atlas() -> &'static GrainAtlas {
    static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
    ATLAS.get_or_init(GrainAtlas::generate)
}

fn pq_code(nits: f64) -> f32 {
    const M1: f64 = 2610.0 / 16384.0;
    const M2: f64 = 2523.0 / 32.0;
    const C1: f64 = 3424.0 / 4096.0;
    const C2: f64 = 2413.0 / 128.0;
    const C3: f64 = 2392.0 / 128.0;
    let power = (nits / 10_000.0).powf(M1);
    ((C1 + C2 * power) / (1.0 + C3 * power)).powf(M2) as f32
}

fn output() -> Output {
    Output {
        width: 1,
        height: 1,
        time_us: 0,
        domain: Domain::Mastered(Master::Pq),
        graphics_white_nits: DEFAULT_GRAPHICS_WHITE_NITS,
    }
}

fn one_pixel(pixel: [f32; 4]) -> Frame {
    Frame::new(1, 1, vec![pixel]).expect("one pixel frame")
}

fn layer<'a>(source: &'a Frame, clip: &'a Clip) -> Layer<'a> {
    Layer {
        source,
        clip,
        lut: None,
        transition: None,
    }
}

fn assert_close(actual: [f32; 4], expected: [f32; 4]) {
    for (value, want) in actual.iter().zip(expected) {
        assert!((value - want).abs() < 1e-4, "{actual:?} != {expected:?}");
    }
}

fn pq_footage_at_1000_nits() -> (Frame, Clip) {
    let code = pq_code(1000.0);
    let clip = Clip {
        source_profile: SourceProfile::Pq,
        ..Clip::default()
    };
    (one_pixel([code, code, code, 1.0]), clip)
}

fn title_over_footage(graphic: [f32; 4]) -> [f32; 4] {
    let (footage, footage_clip) = pq_footage_at_1000_nits();
    let title = one_pixel(graphic);
    let title_clip = Clip {
        kind: ClipKind::Title,
        ..Clip::default()
    };
    let backdrop = compose(&[layer(&footage, &footage_clip)], output(), atlas());
    compose_onto(&backdrop, &[layer(&title, &title_clip)], output(), atlas()).pixel(0, 0)
}

fn footage_linear() -> f32 {
    1000.0 / WORKING_NITS
}

fn graphics_white() -> f32 {
    DEFAULT_GRAPHICS_WHITE_NITS as f32 / WORKING_NITS
}

#[test]
fn an_antialiased_white_edge_mixes_its_coverage_with_the_footage_in_linear_light() {
    let footage_linear = footage_linear();
    let edge = title_over_footage([1.0, 1.0, 1.0, 0.5]);
    assert_close(
        edge,
        [
            0.5 * graphics_white() + 0.5 * footage_linear,
            0.5 * graphics_white() + 0.5 * footage_linear,
            0.5 * graphics_white() + 0.5 * footage_linear,
            1.0,
        ],
    );
}

#[test]
fn a_transparent_shadow_darkens_bright_footage_by_its_opacity_in_linear_light() {
    let footage_linear = footage_linear();
    let shadow = title_over_footage([0.0, 0.0, 0.0, 0.4]);
    assert_close(
        shadow,
        [
            0.6 * footage_linear,
            0.6 * footage_linear,
            0.6 * footage_linear,
            1.0,
        ],
    );
}

#[test]
fn an_opaque_saturated_sdr_graphic_converts_to_bt2020_linear_light_over_bright_footage() {
    let red = title_over_footage([1.0, 0.0, 0.0, 1.0]);
    let white = graphics_white();
    assert_close(
        red,
        [0.627_404 * white, 0.069_097 * white, 0.016_391 * white, 1.0],
    );
}
