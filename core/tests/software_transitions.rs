use framewell_core::compositor::{
    ActiveTransition, Domain, Frame, Layer, Output, compose, progress_at,
};
use framewell_core::model::{Clip, Transition, TransitionKind};
use framewell_core::render::grain::GrainAtlas;
use std::sync::OnceLock;

const TOLERANCE: f32 = 1e-3;
const DURATION_US: i64 = 1_000_000;
const SOURCE: [f32; 4] = [0.8, 0.4, 0.2, 1.0];
const KINDS: [TransitionKind; 3] = [
    TransitionKind::FadeFromBlack,
    TransitionKind::CrossDissolve,
    TransitionKind::Wipe,
];

fn atlas() -> &'static GrainAtlas {
    static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
    ATLAS.get_or_init(GrainAtlas::generate)
}

fn source() -> Frame {
    Frame::new(2, 1, vec![SOURCE; 2]).expect("two pixel frame")
}

fn render(layers: &[Layer<'_>]) -> Frame {
    let output = Output {
        width: 2,
        height: 1,
        time_us: 0,
        domain: Domain::Display,
        graphics_white_nits: framewell_core::model::DEFAULT_GRAPHICS_WHITE_NITS,
    };
    compose(layers, output, atlas())
}

fn incoming_at_midpoint(kind: TransitionKind) -> Frame {
    let source = source();
    let clip = Clip::default();
    let layers = [Layer {
        source: &source,
        clip: &clip,
        lut: None,
        transition: Some(ActiveTransition {
            kind,
            progress: progress_at(Some(DURATION_US), DURATION_US / 2),
        }),
    }];
    render(&layers)
}

fn outgoing_at_midpoint(kind: TransitionKind) -> Frame {
    let source = source();
    let clip = Clip {
        duration_us: DURATION_US,
        transition_out: Some(Transition {
            kind,
            duration_us: DURATION_US,
            ..Transition::default()
        }),
        ..Clip::default()
    };
    let layers = [Layer {
        source: &source,
        clip: &clip,
        lut: None,
        transition: None,
    }];
    let output = Output {
        width: 2,
        height: 1,
        time_us: DURATION_US / 2,
        domain: Domain::Display,
        graphics_white_nits: framewell_core::model::DEFAULT_GRAPHICS_WHITE_NITS,
    };
    compose(&layers, output, atlas())
}

fn expected(kind: TransitionKind, x: usize) -> [f32; 4] {
    match kind {
        TransitionKind::FadeFromBlack => [0.4, 0.2, 0.1, 1.0],
        TransitionKind::CrossDissolve => [0.8, 0.4, 0.2, 0.5],
        TransitionKind::Wipe if x == 0 => SOURCE,
        TransitionKind::Wipe => [0.0; 4],
    }
}

fn assert_pixel(actual: [f32; 4], expected: [f32; 4], label: &str) {
    for (value, want) in actual.iter().zip(expected) {
        assert!(
            (value - want).abs() < TOLERANCE,
            "{label}: {actual:?} != {expected:?}"
        );
    }
}

#[test]
fn every_transition_is_halfway_at_its_midpoint_on_either_edge() {
    for kind in KINDS {
        let incoming = incoming_at_midpoint(kind);
        let outgoing = outgoing_at_midpoint(kind);
        for x in 0..2 {
            let want = expected(kind, x);
            assert_pixel(
                incoming.pixel(x, 0),
                want,
                &format!("incoming {kind:?} x={x}"),
            );
            assert_pixel(
                outgoing.pixel(x, 0),
                want,
                &format!("outgoing {kind:?} x={x}"),
            );
        }
    }
}
