use super::curve_lut;
use crate::model::ColorGrade;

const CREATIVE_LUMA_REC601_V1: [f32; 3] = [0.299, 0.587, 0.114];
const MIN_GAMMA: f32 = 0.01;
const CURVE_STEPS: f32 = 255.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreativeGradeVersion {
    Rec601V1,
}

pub const CREATIVE_GRADE_VERSION: CreativeGradeVersion = CreativeGradeVersion::Rec601V1;

pub fn grade_pixel(rgb: [f32; 3], grade: &ColorGrade) -> [f32; 3] {
    grade_pixel_versioned(rgb, grade, CREATIVE_GRADE_VERSION)
}

pub fn grade_pixel_versioned(
    rgb: [f32; 3],
    grade: &ColorGrade,
    version: CreativeGradeVersion,
) -> [f32; 3] {
    let curve = prepared_curve(grade);
    grade_with_curve_version(rgb, grade, curve.as_ref(), version)
}

pub(crate) fn prepared_curve(grade: &ColorGrade) -> Option<[f32; 256]> {
    (grade.curve.len() >= 2).then(|| curve_lut(&grade.curve))
}

pub(crate) fn grade_with_curve(
    rgb: [f32; 3],
    grade: &ColorGrade,
    curve: Option<&[f32; 256]>,
) -> [f32; 3] {
    grade_with_curve_version(rgb, grade, curve, CREATIVE_GRADE_VERSION)
}

fn grade_with_curve_version(
    rgb: [f32; 3],
    grade: &ColorGrade,
    curve: Option<&[f32; 256]>,
    version: CreativeGradeVersion,
) -> [f32; 3] {
    let ungraded = clamp_unit(rgb);
    let corrected = match grade.auto {
        Some(auto) => lift_gamma_gain(ungraded, auto.lift, auto.gamma, auto.gain),
        None => ungraded,
    };
    let balanced = lift_gamma_gain(corrected, grade.lift, grade.gamma, grade.gain);
    let shaped = match version {
        CreativeGradeVersion::Rec601V1 => shape_rec601_v1(balanced, grade),
    };
    let graded = clamp_unit(shaped.map(|channel| channel + grade.lightness));
    curve.map_or(graded, |table| apply_curve(graded, table))
}

fn clamp_unit(rgb: [f32; 3]) -> [f32; 3] {
    rgb.map(|channel| {
        if channel.is_finite() {
            channel.clamp(0.0, 1.0)
        } else {
            0.0
        }
    })
}

fn lift_gamma_gain(rgb: [f32; 3], lift: [f32; 3], gamma: [f32; 3], gain: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|index| {
        let lifted = gain[index] * (rgb[index] + lift[index] * (1.0 - rgb[index]));
        lifted.max(0.0).powf(1.0 / gamma[index].max(MIN_GAMMA))
    })
}

fn shape_rec601_v1(rgb: [f32; 3], grade: &ColorGrade) -> [f32; 3] {
    let saturated = saturate_rec601_v1(rgb, grade.saturation);
    let radians = grade.hue_degrees.to_radians();
    if radians == 0.0 {
        saturated
    } else {
        hue_rotate_rec601_v1(saturated, radians)
    }
}

fn saturate_rec601_v1(rgb: [f32; 3], amount: f32) -> [f32; 3] {
    let luma: f32 = CREATIVE_LUMA_REC601_V1
        .iter()
        .zip(rgb)
        .map(|(weight, channel)| weight * channel)
        .sum();
    rgb.map(|channel| luma + (channel - luma) * amount)
}

fn hue_rotate_rec601_v1(rgb: [f32; 3], radians: f32) -> [f32; 3] {
    let [red, green, blue] = rgb;
    let luma = 0.299 * red + 0.587 * green + 0.114 * blue;
    let in_phase = 0.596 * red - 0.274 * green - 0.322 * blue;
    let quadrature = 0.211 * red - 0.523 * green + 0.312 * blue;
    let (sin, cos) = radians.sin_cos();
    let turned_i = cos * in_phase - sin * quadrature;
    let turned_q = sin * in_phase + cos * quadrature;
    [
        luma + 0.956 * turned_i + 0.621 * turned_q,
        luma - 0.272 * turned_i - 0.647 * turned_q,
        luma - 1.106 * turned_i + 1.703 * turned_q,
    ]
}

fn apply_curve(rgb: [f32; 3], table: &[f32; 256]) -> [f32; 3] {
    rgb.map(|channel| {
        let position = channel * CURVE_STEPS;
        let lower = position as usize;
        let upper = (lower + 1).min(table.len() - 1);
        table[lower] + position.fract() * (table[upper] - table[lower])
    })
}
