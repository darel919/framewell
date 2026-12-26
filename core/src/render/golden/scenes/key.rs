use crate::model::{BlendMode, ChromaKey, Clip};
use crate::render::golden::scenes::case::{Case, Probe, Rgba};
use crate::render::golden::scenes::compose::{layer, render};
use crate::render::golden::scenes::oracle::composite;
use crate::render::golden::scenes::pattern::{self, SIZE};

const GREY: Rgba = [0.5, 0.5, 0.5, 1.0];
const GREEN: Rgba = [0.0, 1.0, 0.0, 1.0];
const PARTIAL: Rgba = [0.8, 1.0, 0.8, 1.0];
const BLUE: Rgba = [0.0, 0.0, 1.0, 1.0];
const KEY: ChromaKey = ChromaKey {
    color: [0.0, 1.0, 0.0],
    similarity: 0.4,
    smoothness: 0.1,
    spill: 0.2,
};

pub fn cases() -> Vec<Case> {
    vec![green_screen()]
}

fn green_screen() -> Case {
    let backdrop = pattern::solid(GREY);
    let keyed = pattern::columns([GREEN, GREY, PARTIAL, BLUE]);
    let backdrop_clip = Clip::default();
    let key_clip = Clip {
        chroma_key: Some(KEY),
        ..Clip::default()
    };
    let layers = [layer(&backdrop, &backdrop_clip), layer(&keyed, &key_clip)];
    let frame = render(&layers, 0);
    let probes = Probe::grid(SIZE, SIZE, |x, _| expected(x));
    Case {
        name: "chroma_key_green",
        frame,
        probes,
    }
}

fn expected(column: usize) -> Rgba {
    match column {
        0 | 1 => GREY,
        2 => composite(GREY, partial_keyed(), BlendMode::Normal),
        _ => BLUE,
    }
}

fn partial_keyed() -> Rgba {
    let [red, green, blue, _] = PARTIAL;
    let average = (red + blue) / 2.0;
    let limited = (green + KEY.spill * (average - green)).min(green);
    [red, limited, blue, key_alpha([red, green, blue])]
}

fn key_alpha(rgb: [f32; 3]) -> f32 {
    let [cb, cr] = chroma(rgb);
    let [key_cb, key_cr] = chroma(KEY.color);
    let distance = ((cb - key_cb).powi(2) + (cr - key_cr).powi(2)).sqrt();
    ((distance - KEY.similarity) / KEY.smoothness).clamp(0.0, 1.0)
}

fn chroma([red, green, blue]: [f32; 3]) -> [f32; 2] {
    [
        -0.114_572 * red - 0.385_428 * green + 0.5 * blue,
        0.5 * red - 0.454_153 * green - 0.045_847 * blue,
    ]
}
