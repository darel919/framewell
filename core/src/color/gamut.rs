use std::sync::OnceLock;

pub type Matrix3 = [[f64; 3]; 3];
pub type Rgb = [f64; 3];
pub type Chromaticity = [f64; 2];

pub const D65: Chromaticity = [0.3127, 0.3290];
pub const D60: Chromaticity = [0.32168, 0.33767];

const BRADFORD: Matrix3 = [
    [0.8951, 0.2664, -0.1614],
    [-0.7502, 1.7135, 0.0367],
    [0.0389, -0.0685, 1.0296],
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Primaries {
    pub red: Chromaticity,
    pub green: Chromaticity,
    pub blue: Chromaticity,
    pub white: Chromaticity,
}

pub const APPLE_WIDE_GAMUT: Primaries = Primaries {
    red: [0.725, 0.301],
    green: [0.221, 0.814],
    blue: [0.068, -0.076],
    white: D65,
};

pub const ACES_AP0: Primaries = Primaries {
    red: [0.7347, 0.2653],
    green: [0.0, 1.0],
    blue: [0.0001, -0.0770],
    white: D60,
};

pub const REC709: Primaries = Primaries {
    red: [0.64, 0.33],
    green: [0.30, 0.60],
    blue: [0.15, 0.06],
    white: D65,
};

pub const DISPLAY_P3: Primaries = Primaries {
    red: [0.680, 0.320],
    green: [0.265, 0.690],
    blue: [0.150, 0.060],
    white: D65,
};

pub const REC2020: Primaries = Primaries {
    red: [0.708, 0.292],
    green: [0.170, 0.797],
    blue: [0.131, 0.046],
    white: D65,
};

pub fn rec2020_to_rec709() -> &'static Matrix3 {
    static MATRIX: OnceLock<Matrix3> = OnceLock::new();
    MATRIX.get_or_init(|| transform_between(&REC2020, &REC709))
}

pub fn rec709_to_rec2020() -> &'static Matrix3 {
    static MATRIX: OnceLock<Matrix3> = OnceLock::new();
    MATRIX.get_or_init(|| transform_between(&REC709, &REC2020))
}

pub fn display_p3_to_rec2020() -> &'static Matrix3 {
    static MATRIX: OnceLock<Matrix3> = OnceLock::new();
    MATRIX.get_or_init(|| transform_between(&DISPLAY_P3, &REC2020))
}

pub fn display_p3_to_rec709() -> &'static Matrix3 {
    static MATRIX: OnceLock<Matrix3> = OnceLock::new();
    MATRIX.get_or_init(|| transform_between(&DISPLAY_P3, &REC709))
}

pub fn awg_to_ap0() -> &'static Matrix3 {
    static MATRIX: OnceLock<Matrix3> = OnceLock::new();
    MATRIX.get_or_init(|| transform_between(&APPLE_WIDE_GAMUT, &ACES_AP0))
}

pub fn ap0_to_rec709() -> &'static Matrix3 {
    static MATRIX: OnceLock<Matrix3> = OnceLock::new();
    MATRIX.get_or_init(|| transform_between(&ACES_AP0, &REC709))
}

pub fn transform_between(source: &Primaries, destination: &Primaries) -> Matrix3 {
    let adaptation = chromatic_adaptation(source.white, destination.white);
    let source_to_xyz = rgb_to_xyz(source);
    let xyz_to_destination = invert(&rgb_to_xyz(destination));
    multiply(&xyz_to_destination, &multiply(&adaptation, &source_to_xyz))
}

pub fn rgb_to_xyz(primaries: &Primaries) -> Matrix3 {
    let columns = [primaries.red, primaries.green, primaries.blue].map(chromaticity_to_xyz);
    let base: Matrix3 = std::array::from_fn(|row| std::array::from_fn(|col| columns[col][row]));
    let scale = apply(&invert(&base), chromaticity_to_xyz(primaries.white));
    std::array::from_fn(|row| std::array::from_fn(|col| base[row][col] * scale[col]))
}

pub fn chromatic_adaptation(from: Chromaticity, to: Chromaticity) -> Matrix3 {
    let source = apply(&BRADFORD, chromaticity_to_xyz(from));
    let destination = apply(&BRADFORD, chromaticity_to_xyz(to));
    let scale: Matrix3 = std::array::from_fn(|row| {
        std::array::from_fn(|col| {
            if row == col {
                destination[row] / source[row]
            } else {
                0.0
            }
        })
    });
    multiply(&invert(&BRADFORD), &multiply(&scale, &BRADFORD))
}

pub fn multiply(left: &Matrix3, right: &Matrix3) -> Matrix3 {
    std::array::from_fn(|row| {
        std::array::from_fn(|col| (0..3).map(|k| left[row][k] * right[k][col]).sum::<f64>())
    })
}

pub fn apply(matrix: &Matrix3, rgb: Rgb) -> Rgb {
    std::array::from_fn(|row| (0..3).map(|col| matrix[row][col] * rgb[col]).sum::<f64>())
}

pub fn invert(matrix: &Matrix3) -> Matrix3 {
    let [[a, b, c], [d, e, f], [g, h, i]] = *matrix;
    let cofactors = [
        [e * i - f * h, f * g - d * i, d * h - e * g],
        [c * h - b * i, a * i - c * g, b * g - a * h],
        [b * f - c * e, c * d - a * f, a * e - b * d],
    ];
    let determinant = a * cofactors[0][0] + b * cofactors[0][1] + c * cofactors[0][2];
    std::array::from_fn(|row| std::array::from_fn(|col| cofactors[col][row] / determinant))
}

fn chromaticity_to_xyz([x, y]: Chromaticity) -> Rgb {
    [x / y, 1.0, (1.0 - x - y) / y]
}
