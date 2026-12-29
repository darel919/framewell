use crate::compositor::{ActiveTransition, Layer};
use crate::model::{Clip, Transition, TransitionKind};
use crate::render::golden::scenes::case::{Case, Probe, Rgba};
use crate::render::golden::scenes::compose::{layer, render};
use crate::render::golden::scenes::pattern::{self, SIZE};

const DURATION_US: i64 = 1_000_000;
const MIDPOINT: f32 = 0.5;

pub fn cases() -> Vec<Case> {
    vec![
        incoming(
            "transition_fade_from_black_midpoint",
            TransitionKind::FadeFromBlack,
        ),
        incoming(
            "transition_cross_dissolve_midpoint",
            TransitionKind::CrossDissolve,
        ),
        incoming("transition_wipe_midpoint", TransitionKind::Wipe),
        outgoing_wipe(),
    ]
}

fn incoming(name: &'static str, kind: TransitionKind) -> Case {
    let source = pattern::checker();
    let clip = Clip::default();
    let active = ActiveTransition {
        kind,
        progress: MIDPOINT,
    };
    let layers = [Layer {
        transition: Some(active),
        ..layer(&source, &clip)
    }];
    let frame = render(&layers, 0);
    let probes = Probe::grid(SIZE, SIZE, |x, y| expected(kind, source.pixel(x, y), x));
    Case {
        name,
        frame,
        probes,
    }
}

fn outgoing_wipe() -> Case {
    let source = pattern::checker();
    let clip = Clip {
        duration_us: DURATION_US,
        transition_out: Some(Transition {
            kind: TransitionKind::Wipe,
            duration_us: DURATION_US,
            ..Transition::default()
        }),
        ..Clip::default()
    };
    let frame = render(&[layer(&source, &clip)], DURATION_US / 2);
    let probes = Probe::grid(SIZE, SIZE, |x, y| {
        expected(TransitionKind::Wipe, source.pixel(x, y), x)
    });
    Case {
        name: "transition_out_wipe_midpoint",
        frame,
        probes,
    }
}

fn expected(kind: TransitionKind, [red, green, blue, alpha]: Rgba, x: usize) -> Rgba {
    let revealed = ((x as f32 + 0.5) / SIZE as f32) <= MIDPOINT;
    match kind {
        TransitionKind::FadeFromBlack => [red * MIDPOINT, green * MIDPOINT, blue * MIDPOINT, alpha],
        TransitionKind::CrossDissolve => [red, green, blue, alpha * MIDPOINT],
        TransitionKind::Wipe if revealed => [red, green, blue, alpha],
        TransitionKind::Wipe => [0.0; 4],
    }
}
