mod case;
mod reference;

use case::Case;

pub use case::check_probes;
pub use reference::{check_capture, check_stored, regenerate_requested};

pub fn cases() -> Vec<Case> {
    framewell_core::render::golden::scenes::all()
        .into_iter()
        .map(|case| Case {
            name: case.name,
            frame: case.frame.software(),
            probes: case
                .probes
                .into_iter()
                .map(|probe| case::Probe {
                    x: probe.x,
                    y: probe.y,
                    expected: probe.expected,
                })
                .collect(),
        })
        .collect()
}
