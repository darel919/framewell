use crate::model::{Clip, ColorGrade, GradeMask};
use crate::render::golden::scenes::case::{Case, Probe};
use crate::render::golden::scenes::compose::{layer, render};
use crate::render::golden::scenes::oracle::luma;
use crate::render::golden::scenes::pattern::{self, SIZE};

pub fn cases() -> Vec<Case> {
    vec![
        rectangle("mask_rectangle", false),
        rectangle("mask_rectangle_inverted", true),
    ]
}

fn rectangle(name: &'static str, invert: bool) -> Case {
    let source = pattern::ramp();
    let clip = Clip {
        color: ColorGrade {
            saturation: 0.0,
            ..ColorGrade::default()
        },
        mask: Some(GradeMask {
            invert,
            ..GradeMask::default()
        }),
        ..Clip::default()
    };
    let frame = render(&[layer(&source, &clip)], 0);
    let probes = Probe::grid(SIZE, SIZE, |x, y| {
        let [red, green, blue, alpha] = source.pixel(x, y);
        let inside = (1..SIZE - 1).contains(&x) && (1..SIZE - 1).contains(&y);
        if inside != invert {
            let gray = luma([red, green, blue]);
            [gray, gray, gray, alpha]
        } else {
            [red, green, blue, alpha]
        }
    });
    Case {
        name,
        frame,
        probes,
    }
}
