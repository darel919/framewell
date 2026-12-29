use framewell_core::color::hdr::{pq_eotf, pq_oetf};
use framewell_core::color::master::{Master, encode_composite};
use framewell_core::compositor::{Domain, Frame, Gamut, Layer, Output, compose, compose_onto};
use framewell_core::model::{Clip, ClipKind, ColourTransfer, LutColourSpace, SourceProfile};
use framewell_core::render::grain::GrainAtlas;
use framewell_core::render::{Lut3d, LutDomain};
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
        graphics_white_nits: framewell_core::model::DEFAULT_GRAPHICS_WHITE_NITS,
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
    let expected = [0.153_02, 0.009_28, -0.000_24];
    for (value, reference) in [r, g, b].into_iter().zip(expected) {
        assert!((f64::from(value) - reference).abs() < 4e-4);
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

#[test]
fn selected_graphics_white_scales_linear_rgb_once_in_pq_and_hlg() {
    let footage_nits = 600.0;
    let footage = one_pixel([
        pq_oetf(footage_nits) as f32,
        pq_oetf(footage_nits) as f32,
        pq_oetf(footage_nits) as f32,
        1.0,
    ]);
    let footage_clip = Clip {
        source_profile: SourceProfile::Pq,
        ..Clip::default()
    };
    let selected_nits = 300;
    let cases = [
        (ClipKind::Title, [1.0; 4], None, [300.0; 3]),
        (ClipKind::Caption, [1.0, 1.0, 1.0, 0.25], None, [525.0; 3]),
        (ClipKind::Title, [0.0, 0.0, 0.0, 0.5], None, [300.0; 3]),
        (ClipKind::Generator, [1.0; 4], None, [300.0; 3]),
        (
            ClipKind::Media,
            [0.5, 0.5, 0.5, 1.0],
            Some(Gamut::Rec709),
            [64.212; 3],
        ),
        (
            ClipKind::Media,
            [1.0, 0.0, 0.0, 1.0],
            Some(Gamut::DisplayP3),
            [226.14, 13.71, -0.36],
        ),
        (ClipKind::Media, [1.0; 4], None, [300.0; 3]),
    ];
    for master in [Master::Pq, Master::Hlg] {
        let output = Output {
            graphics_white_nits: selected_nits,
            ..output(master)
        };
        for (kind, pixel, gamut, expected) in cases {
            let clip = Clip {
                kind,
                ..Clip::default()
            };
            let frame = one_pixel(pixel);
            let frame = if let Some(gamut) = gamut {
                frame.as_still(gamut)
            } else {
                frame
            };
            let composite = compose(
                &[layer(&footage, &footage_clip), layer(&frame, &clip)],
                output,
                atlas(),
            );
            let [red, green, blue, alpha] = composite.pixel(0, 0);
            assert_eq!(alpha, 1.0);
            for (channel, expected) in [red, green, blue].into_iter().zip(expected) {
                let nits = 1000.0 * f64::from(channel);
                assert!(
                    (nits - expected).abs() < 0.6,
                    "{master:?} {kind:?}: {nits} != {expected}"
                );
            }
        }
    }
}

#[test]
fn hdr_video_keeps_its_nits_whatever_the_selected_graphics_white() {
    let footage_nits = 600.0;
    let code = pq_oetf(footage_nits) as f32;
    let video = one_pixel([code, code, code, 1.0]);
    let clip = Clip {
        kind: ClipKind::Media,
        source_profile: SourceProfile::Pq,
        ..Clip::default()
    };
    let output = Output {
        graphics_white_nits: 300,
        ..output(Master::Pq)
    };
    let [red, _, _, _] = compose(&[layer(&video, &clip)], output, atlas()).pixel(0, 0);
    assert!((1000.0 * f64::from(red) - footage_nits).abs() < 0.6);
}

fn halved_pq_look() -> Lut3d {
    let mut rgb = Vec::with_capacity(24);
    for blue in 0..2 {
        for green in 0..2 {
            for red in 0..2 {
                rgb.extend([red, green, blue].map(|corner| corner as f32 * 0.5));
            }
        }
    }
    Lut3d {
        size: 2,
        rgb,
        domain: LutDomain::UNIT,
    }
}

#[test]
fn a_pq_look_on_sdr_video_sees_the_selected_graphics_white_and_scales_it_once() {
    let lut = halved_pq_look();
    let video = one_pixel([1.0; 4]);
    let clip = Clip {
        kind: ClipKind::Media,
        lut_colour_space: LutColourSpace::Pq,
        ..Clip::default()
    };
    let layer = Layer {
        source: &video,
        clip: &clip,
        lut: Some(&lut),
        transition: None,
    };
    let output = Output {
        graphics_white_nits: 300,
        ..output(Master::Pq)
    };
    let [red, green, blue, _] = compose(&[layer], output, atlas()).pixel(0, 0);
    let expected = pq_eotf(0.5 * pq_oetf(300.0));
    for channel in [red, green, blue] {
        let nits = 1000.0 * f64::from(channel);
        assert!(
            (nits - expected).abs() < 0.01 * expected,
            "{nits} != {expected}"
        );
    }
}
