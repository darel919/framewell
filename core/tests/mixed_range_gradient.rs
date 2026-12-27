use framewell_core::color::master::Master;
use framewell_core::compositor::{Domain, Frame, Layer, Output, compose};
use framewell_core::model::{Clip, DEFAULT_GRAPHICS_WHITE_NITS, SourceProfile};
use framewell_core::render::grain::GrainAtlas;
use std::sync::OnceLock;

const WHITE_NITS: f64 = 203.0;
const CODES: usize = 1024;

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
        graphics_white_nits: DEFAULT_GRAPHICS_WHITE_NITS,
    }
}

fn composite_of(code: f32, profile: SourceProfile, master: Master) -> f32 {
    let source = Frame::new(1, 1, vec![[code, code, code, 1.0]]).expect("pixel frame");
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
    compose(&layers, output(master), atlas()).pixel(0, 0)[1]
}

fn pq_nits(signal: f64) -> f64 {
    let m1 = 2610.0 / 16384.0;
    let m2 = 2523.0 / 4096.0 * 128.0;
    let c1 = 3424.0 / 4096.0;
    let c2 = 2413.0 / 4096.0 * 32.0;
    let c3 = 2392.0 / 4096.0 * 32.0;
    let power = signal.powf(1.0 / m2);
    let linear = ((power - c1).max(0.0) / (c2 - c3 * power)).powf(1.0 / m1);
    10_000.0 * linear
}

fn hlg_scene(signal: f64) -> f64 {
    let a: f64 = 0.178_832_77;
    let b = 1.0 - 4.0 * a;
    let c = 0.5 - a * (4.0 * a).ln();
    if signal <= 0.5 {
        signal * signal / 3.0
    } else {
        (((signal - c) / a).exp() + b) / 12.0
    }
}

fn hlg_nits(signal: f64) -> f64 {
    1000.0 * hlg_scene(signal).powf(1.2)
}

fn assert_close(actual: f32, expected: f64, context: &str) {
    let tolerance = 1e-5 + 1e-4 * expected.abs();
    assert!(
        (f64::from(actual) - expected).abs() <= tolerance,
        "{context}: {actual} vs analytic {expected}"
    );
}

#[test]
fn t19_pq_ramp_keeps_every_10_bit_code_distinct_and_matches_the_analytic_eotf() {
    let mut previous = f32::NEG_INFINITY;
    for index in 0..CODES {
        let code = (index as f64 / (CODES - 1) as f64) as f32;
        let value = composite_of(code, SourceProfile::Pq, Master::Pq);
        assert_close(
            value,
            pq_nits(f64::from(code)) / WHITE_NITS,
            &format!("PQ code {index}"),
        );
        assert!(value > previous, "plateau or reversal at PQ code {index}");
        previous = value;
    }
}

#[test]
fn t19_superwhite_pq_and_hlg_are_not_clipped_before_the_output_mapping() {
    let pq_peak = composite_of(1.0, SourceProfile::Pq, Master::Pq);
    assert_close(pq_peak, 10_000.0 / WHITE_NITS, "PQ 10,000 nit superwhite");
    let pq_thousand = composite_of(pq_code(1000.0) as f32, SourceProfile::Pq, Master::Pq);
    assert_close(pq_thousand, 1000.0 / WHITE_NITS, "PQ 1,000 nit patch");
    let hlg_peak = composite_of(1.0, SourceProfile::Hlg, Master::Hlg);
    assert_close(
        hlg_peak,
        hlg_nits(1.0) / WHITE_NITS,
        "HLG full-signal superwhite",
    );
    assert!(pq_peak > 1.0 && hlg_peak > 1.0);
}

fn pq_code(nits: f64) -> f64 {
    let m1 = 2610.0 / 16384.0;
    let m2 = 2523.0 / 4096.0 * 128.0;
    let c1 = 3424.0 / 4096.0;
    let c2 = 2413.0 / 4096.0 * 32.0;
    let c3 = 2392.0 / 4096.0 * 32.0;
    let y = (nits / 10_000.0).powf(m1);
    ((c1 + c2 * y) / (1.0 + c3 * y)).powf(m2)
}
