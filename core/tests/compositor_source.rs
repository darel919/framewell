use framewell_core::color::log2::encode;
use framewell_core::compositor::{Domain, Frame, Layer, Output, compose};
use framewell_core::model::{Clip, SourceProfile};
use framewell_core::render::grain::GrainAtlas;
use std::sync::OnceLock;

const EIGHTEEN_PERCENT_REC709_CODE: f32 = 0.409008;

fn atlas() -> &'static GrainAtlas {
    static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
    ATLAS.get_or_init(GrainAtlas::generate)
}

fn grey_code_pixel(profile: SourceProfile) -> [f32; 4] {
    let code = encode(0.18) as f32;
    let source = Frame::new(1, 1, vec![[code, code, code, 1.0]]).expect("one pixel frame");
    let clip = Clip {
        source_profile: profile,
        ..Clip::default()
    };
    let layers = [Layer {
        source: &source,
        clip: &clip,
        lut: None,
        transition: None,
    }];
    let output = Output {
        width: 1,
        height: 1,
        time_us: 0,
        domain: Domain::Display,
        graphics_white_nits: framewell_core::model::DEFAULT_GRAPHICS_WHITE_NITS,
    };
    compose(&layers, output, atlas()).pixel(0, 0)
}

#[test]
fn apple_log2_eighteen_percent_grey_becomes_rec709_eighteen_percent_grey() {
    let [red, green, blue, alpha] = grey_code_pixel(SourceProfile::AppleLog2);
    for channel in [red, green, blue] {
        assert!(
            (channel - EIGHTEEN_PERCENT_REC709_CODE).abs() < 1e-5,
            "colour is {channel}"
        );
    }
    assert!((alpha - 1.0).abs() < 1e-6, "alpha is {alpha}");
}

#[test]
fn unlabelled_source_keeps_its_code_values() {
    let code = encode(0.18) as f32;
    let [red, green, blue, _] = grey_code_pixel(SourceProfile::Auto);
    for channel in [red, green, blue] {
        assert!((channel - code).abs() < 1e-5, "colour is {channel}");
    }
}
