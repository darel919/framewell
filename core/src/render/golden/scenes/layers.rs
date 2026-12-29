use crate::model::BlendMode;
use crate::render::golden::scenes::case::{Case, Probe};
use crate::render::golden::scenes::compose::{layer, render, with_opacity};
use crate::render::golden::scenes::oracle::{composite, scaled_alpha};
use crate::render::golden::scenes::pattern::{self, SIZE};

pub fn cases() -> Vec<Case> {
    vec![stack()]
}

fn stack() -> Case {
    let bottom = pattern::ramp();
    let middle = pattern::checker();
    let top = pattern::solid([0.2, 0.6, 0.9, 1.0]);
    let bottom_clip = with_opacity(1.0);
    let middle_clip = with_opacity(0.25);
    let top_clip = with_opacity(0.5);
    let layers = [
        layer(&bottom, &bottom_clip),
        layer(&middle, &middle_clip),
        layer(&top, &top_clip),
    ];
    let frame = render(&layers, 0);
    let probes = Probe::grid(SIZE, SIZE, |x, y| {
        let beneath = composite(
            bottom.pixel(x, y),
            scaled_alpha(middle.pixel(x, y), 0.25),
            BlendMode::Normal,
        );
        composite(
            beneath,
            scaled_alpha(top.pixel(x, y), 0.5),
            BlendMode::Normal,
        )
    });
    Case {
        name: "layers_opacity_stack",
        frame,
        probes,
    }
}
