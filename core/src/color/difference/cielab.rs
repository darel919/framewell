use crate::color::gamut::{REC709, rgb_to_xyz};
use crate::color::reference::{MatrixRows, Rgb, apply_rows};
use std::sync::OnceLock;

pub type Lab = [f64; 3];

const EPSILON: f64 = 216.0 / 24389.0;
const KAPPA: f64 = 24389.0 / 27.0;

pub fn rec709_to_lab(linear: Rgb) -> Lab {
    let xyz = apply_rows(rec709_to_xyz(), linear);
    let white = apply_rows(rec709_to_xyz(), [1.0; 3]);
    xyz_to_lab(xyz, white)
}

fn rec709_to_xyz() -> &'static MatrixRows {
    static MATRIX: OnceLock<MatrixRows> = OnceLock::new();
    MATRIX.get_or_init(|| rgb_to_xyz(&REC709))
}

fn xyz_to_lab(xyz: Rgb, white: Rgb) -> Lab {
    let [fx, fy, fz] = std::array::from_fn(|index| pivot(xyz[index] / white[index]));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

fn pivot(ratio: f64) -> f64 {
    if ratio > EPSILON {
        ratio.cbrt()
    } else {
        (KAPPA * ratio + 16.0) / 116.0
    }
}
