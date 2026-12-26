use framewell_core::color::hdr::pq_oetf;
use framewell_core::color::master::{Master, encode_composite};
use framewell_core::compositor::{Domain, Frame, Gamut, Layer, Output, compose, compose_onto};
use framewell_core::model::{Clip, ClipKind, ColourTransfer, SourceProfile};
use framewell_core::render::grain::GrainAtlas;
use std::sync::OnceLock;

fn atlas() -> &'static GrainAtlas {
    static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
    ATLAS.get_or_init(GrainAtlas::generate)
}

fn output(master: Master) -> Output {
    Output {
        width: 1,
        height: 1,
        time_us: 0,
        domain: Domain::Mastered(master),
    }
}

fn one_pixel(pixel: [f32; 4]) -> Frame {
    Frame::new(1, 1, vec![pixel]).expect("non-empty frame")
}

fn layer<'a>(source: &'a Frame, clip: &'a Clip) -> Layer<'a> {
    Layer {
        source,
        clip,
        lut: None,
        transition: None,
    }
}

#[test]
fn a_title_tagged_pq_is_still_sdr_graphics_white_at_203_nits() {
    let white = one_pixel([1.0; 4]);
    let title = Clip {
        kind: ClipKind::Title,
        source_profile: SourceProfile::Pq,
        ..Clip::default()
    };
    let frame = compose(&[layer(&white, &title)], output(Master::Pq), atlas());
    let [red, green, blue, alpha] = frame.pixel(0, 0);
    assert!((alpha - 1.0).abs() < 1e-6);
    let code = encode_composite(
        Master::Pq,
        ColourTransfer::Pq,
        [red, green, blue].map(f64::from),
    );
    assert!(
        code.iter()
            .all(|value| (f64::from(*value) - pq_oetf(203.0)).abs() < 1e-4)
    );
}

#[test]
fn a_display_p3_still_keeps_its_saturated_red_in_rec2020_linear_light() {
    let red = one_pixel([1.0, 0.0, 0.0, 1.0]).as_still(Gamut::DisplayP3);
    let still = Clip::default();
    let frame = compose(&[layer(&red, &still)], output(Master::Pq), atlas());
    let [r, g, b, _] = frame.pixel(0, 0);
    let expected = [0.7538, 0.0457, -0.0012];
    for (value, reference) in [r, g, b].into_iter().zip(expected) {
        assert!((f64::from(value) - reference).abs() < 2e-3);
    }
}

#[test]
fn an_adjustment_over_sdr_graphics_keeps_the_backdrop_unchanged() {
    let grey = one_pixel([0.5, 0.5, 0.5, 1.0]);
    let title = Clip::default();
    let backdrop = compose(&[layer(&grey, &title)], output(Master::Sdr), atlas());
    let adjustment = Clip {
        kind: ClipKind::Adjustment,
        ..Clip::default()
    };
    let adjusted = compose_onto(
        &backdrop,
        &[layer(&backdrop, &adjustment)],
        output(Master::Sdr),
        atlas(),
    );
    for channel in 0..4 {
        let before = backdrop.pixel(0, 0)[channel];
        let after = adjusted.pixel(0, 0)[channel];
        assert!((before - after).abs() < 1e-4);
    }
}

#[test]
fn a_translucent_graphic_over_bright_footage_blends_in_linear_light() {
    let footage = one_pixel([1.0, 1.0, 1.0, 1.0]);
    let bright = Clip {
        source_profile: SourceProfile::Pq,
        ..Clip::default()
    };
    let shadow = one_pixel([0.0, 0.0, 0.0, 0.5]);
    let title = Clip {
        kind: ClipKind::Title,
        ..Clip::default()
    };
    let backdrop = compose(&[layer(&footage, &bright)], output(Master::Pq), atlas());
    let composed = compose_onto(
        &backdrop,
        &[layer(&shadow, &title)],
        output(Master::Pq),
        atlas(),
    );
    let [red, green, blue, alpha] = composed.pixel(0, 0);
    assert!((alpha - 1.0).abs() < 1e-6);
    let bright_values = backdrop.pixel(0, 0);
    for (value, footage_value) in [red, green, blue].into_iter().zip(bright_values) {
        assert!(footage_value > 1.0);
        assert!((value - 0.5 * footage_value).abs() < 1e-5 * footage_value);
    }
}
