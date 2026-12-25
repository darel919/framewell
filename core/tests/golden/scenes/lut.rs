use crate::golden::case::{Case, Probe};
use crate::golden::compose::{layer, render};
use crate::golden::oracle::{mix, opaque};
use crate::golden::pattern::{self, SIZE};
use framewell_core::compositor::Layer;
use framewell_core::model::Clip;
use framewell_core::render::{Lut3d, LutDomain};

const INPUT: [f32; 3] = [0.25, 0.5, 0.75];

pub fn cases() -> Vec<Case> {
    vec![
        intensity("lut_intensity_full", 1.0),
        intensity("lut_intensity_zero", 0.0),
    ]
}

fn intensity(name: &'static str, amount: f32) -> Case {
    let source = pattern::solid(opaque(INPUT));
    let lut = red_inverted_blue_halved();
    let clip = Clip {
        lut_intensity: amount,
        ..Clip::default()
    };
    let layers = [Layer {
        lut: Some(&lut),
        ..layer(&source, &clip)
    }];
    let frame = render(&layers, 0);
    let mapped = [1.0 - INPUT[0], INPUT[1], 0.5 * INPUT[2]];
    let expected = opaque(mix(INPUT, mapped, amount));
    let probes = Probe::grid(SIZE, SIZE, move |_, _| expected);
    Case {
        name,
        frame,
        probes,
    }
}

fn red_inverted_blue_halved() -> Lut3d {
    let mut rgb = Vec::with_capacity(2 * 2 * 2 * 3);
    for blue in 0..2 {
        for green in 0..2 {
            for red in 0..2 {
                rgb.extend([1.0 - red as f32, green as f32, 0.5 * blue as f32]);
            }
        }
    }
    Lut3d {
        size: 2,
        rgb,
        domain: LutDomain::UNIT,
    }
}
