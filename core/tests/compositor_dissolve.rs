use framewell_core::color::hdr::{hlg_display_nits_to_signal, pq_oetf};
use framewell_core::color::master::{Master, encode_composite};
use framewell_core::compositor::{
    ActiveTransition, Domain, Frame, Layer, Output, compose, compose_onto,
};
use framewell_core::model::{Clip, ColourTransfer, SourceProfile, TransitionKind};
use framewell_core::render::grain::GrainAtlas;
use std::sync::OnceLock;

fn atlas() -> &'static GrainAtlas {
    static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
    ATLAS.get_or_init(GrainAtlas::generate)
}

fn output() -> Output {
    Output {
        width: 1,
        height: 1,
        time_us: 0,
        domain: Domain::Mastered(Master::Pq),
        graphics_white_nits: framewell_core::model::DEFAULT_GRAPHICS_WHITE_NITS,
    }
}

fn patch(code: f32) -> Frame {
    Frame::new(1, 1, vec![[code, code, code, 1.0]]).expect("non-empty frame")
}

fn pq_code(pixel: [f32; 4]) -> f64 {
    let [red, green, blue, _] = pixel;
    f64::from(
        encode_composite(
            Master::Pq,
            ColourTransfer::Pq,
            [red, green, blue].map(f64::from),
        )[0],
    )
}

fn clip_as(profile: SourceProfile) -> Clip {
    Clip {
        source_profile: profile,
        ..Clip::default()
    }
}

fn dissolve(progress: f32) -> Option<ActiveTransition> {
    Some(ActiveTransition {
        kind: TransitionKind::CrossDissolve,
        progress,
    })
}

#[test]
fn a_pq_and_hlg_dissolve_mixes_linear_light_not_encoded_signals() {
    let pq = patch(pq_oetf(100.0) as f32);
    let hlg = patch(hlg_display_nits_to_signal([300.0; 3])[0] as f32);
    let pq_clip = clip_as(SourceProfile::Pq);
    let hlg_clip = clip_as(SourceProfile::Hlg);
    let base = compose(
        &[Layer {
            source: &pq,
            clip: &pq_clip,
            lut: None,
            transition: None,
        }],
        output(),
        atlas(),
    );
    let blended = compose_onto(
        &base,
        &[Layer {
            source: &hlg,
            clip: &hlg_clip,
            lut: None,
            transition: dissolve(0.5),
        }],
        output(),
        atlas(),
    );
    let linear_mean = pq_oetf(200.0);
    let encoded_mean = (pq_oetf(100.0) + hlg_display_nits_to_signal([300.0; 3])[0]) / 2.0;
    assert!((pq_code(blended.pixel(0, 0)) - linear_mean).abs() < 1e-3);
    assert!((linear_mean - encoded_mean).abs() > 1e-2);
}

#[test]
fn an_sdr_insert_and_an_hlg_dissolve_keep_their_declared_scale_without_a_second_tone_map() {
    let pq = patch(pq_oetf(1000.0) as f32);
    let sdr = patch(1.0);
    let hlg = patch(hlg_display_nits_to_signal([1000.0; 3])[0] as f32);
    let pq_clip = clip_as(SourceProfile::Pq);
    let sdr_clip = clip_as(SourceProfile::Rec709);
    let hlg_clip = clip_as(SourceProfile::Hlg);
    let base = compose(
        &[Layer {
            source: &pq,
            clip: &pq_clip,
            lut: None,
            transition: None,
        }],
        output(),
        atlas(),
    );
    let with_insert = compose_onto(
        &base,
        &[Layer {
            source: &sdr,
            clip: &sdr_clip,
            lut: None,
            transition: None,
        }],
        output(),
        atlas(),
    );
    let blended = compose_onto(
        &with_insert,
        &[Layer {
            source: &hlg,
            clip: &hlg_clip,
            lut: None,
            transition: dissolve(0.5),
        }],
        output(),
        atlas(),
    );
    let expected = pq_oetf((203.0 + 1000.0) / 2.0);
    assert!((pq_code(blended.pixel(0, 0)) - expected).abs() < 1e-3);
}
