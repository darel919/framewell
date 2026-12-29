use super::signal::Signal;
use crate::color::reference::{Rgb, encoded_ycbcr};

const PRIMARIES_AND_SECONDARIES: [(&str, Rgb); 6] = [
    ("red", [1.0, 0.0, 0.0]),
    ("yellow", [1.0, 1.0, 0.0]),
    ("green", [0.0, 1.0, 0.0]),
    ("cyan", [0.0, 1.0, 1.0]),
    ("blue", [0.0, 0.0, 1.0]),
    ("magenta", [1.0, 0.0, 1.0]),
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Target {
    pub name: &'static str,
    pub cb: f64,
    pub cr: f64,
}

pub fn chroma_targets(signal: Signal) -> Vec<Target> {
    PRIMARIES_AND_SECONDARIES
        .iter()
        .map(|&(name, rgb)| {
            let [_, cb, cr] = encoded_ycbcr(rgb, signal.matrix());
            Target { name, cb, cr }
        })
        .collect()
}
