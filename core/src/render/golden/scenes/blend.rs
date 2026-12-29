use crate::model::{BlendMode, Clip};
use crate::render::golden::scenes::case::{Case, Probe};
use crate::render::golden::scenes::compose::{layer, render, with_opacity};
use crate::render::golden::scenes::oracle::{composite, scaled_alpha};
use crate::render::golden::scenes::pattern::{self, SIZE};

const MODES: [(&str, BlendMode); 5] = [
    ("blend_normal", BlendMode::Normal),
    ("blend_add", BlendMode::Add),
    ("blend_multiply", BlendMode::Multiply),
    ("blend_screen", BlendMode::Screen),
    ("blend_overlay", BlendMode::Overlay),
];

pub fn cases() -> Vec<Case> {
    MODES
        .into_iter()
        .map(|(name, mode)| blend_case(name, mode))
        .collect()
}

fn blend_case(name: &'static str, mode: BlendMode) -> Case {
    let backdrop = pattern::ramp();
    let source = pattern::checker();
    let backdrop_clip = with_opacity(1.0);
    let source_clip = Clip {
        blend_mode: mode,
        ..with_opacity(0.5)
    };
    let layers = [
        layer(&backdrop, &backdrop_clip),
        layer(&source, &source_clip),
    ];
    let frame = render(&layers, 0);
    let probes = Probe::grid(SIZE, SIZE, |x, y| {
        composite(
            backdrop.pixel(x, y),
            scaled_alpha(source.pixel(x, y), 0.5),
            mode,
        )
    });
    Case {
        name,
        frame,
        probes,
    }
}
