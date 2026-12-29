use framewell_core::color::master::{Master, encode_composite};
use framewell_core::compositor::{Domain, Frame, Layer, Output, compose};
use framewell_core::model::{Clip, ColourTransfer};
use framewell_core::render::grain::GrainAtlas;
use std::sync::OnceLock;

fn atlas() -> &'static GrainAtlas {
    static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
    ATLAS.get_or_init(GrainAtlas::generate)
}

#[test]
fn sdr_white_is_the_reference_white_of_a_pq_master_and_encodes_at_203_nits() {
    let source = Frame::new(1, 1, vec![[1.0; 4]]).expect("non-empty frame");
    let clip = Clip::default();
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
        domain: Domain::Mastered(Master::Pq),
        graphics_white_nits: framewell_core::model::DEFAULT_GRAPHICS_WHITE_NITS,
    };
    let [red, green, blue, alpha] = compose(&layers, output, atlas()).pixel(0, 0);
    for value in [red, green, blue] {
        assert!((value - 0.203).abs() < 1e-5);
    }
    assert!((alpha - 1.0).abs() < 1e-5);
    let code = encode_composite(
        Master::Pq,
        ColourTransfer::Pq,
        [red, green, blue].map(f64::from),
    );
    assert!(code.iter().all(|value| (value - 0.580_689).abs() < 1e-4));
}
