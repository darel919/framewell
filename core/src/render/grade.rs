use super::curve_lut;
use crate::model::ColorGrade;

const CREATIVE_LUMA_REC709_V1: [f32; 3] = [0.2126, 0.7152, 0.0722];
const PB_SCALE: f32 = 1.8556;
const PR_SCALE: f32 = 1.5748;
const GREEN_FROM_PB: f32 = -0.187_324_27;
const GREEN_FROM_PR: f32 = -0.468_124_27;
const MIN_GAMMA: f32 = 0.01;
const CURVE_STEPS: f32 = 255.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreativeGradeVersion {
    Rec709V1,
}

pub const CREATIVE_GRADE_VERSION: CreativeGradeVersion = CreativeGradeVersion::Rec709V1;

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
    let ungraded = finite_rgb(rgb);
    let corrected = match grade.auto {
        Some(auto) => lift_gamma_gain(ungraded, auto.lift, auto.gamma, auto.gain),
        None => ungraded,
    };
    let balanced = lift_gamma_gain(corrected, grade.lift, grade.gamma, grade.gain);
    let shaped = match version {
        CreativeGradeVersion::Rec709V1 => shape_rec709_v1(balanced, grade),
    };
    let graded = finite_rgb(shaped.map(|channel| channel + grade.lightness));
    curve.map_or(graded, |table| apply_curve(graded, table))
}

fn finite_rgb(rgb: [f32; 3]) -> [f32; 3] {
    rgb.map(|channel| if channel.is_finite() { channel } else { 0.0 })
}

fn lift_gamma_gain(rgb: [f32; 3], lift: [f32; 3], gamma: [f32; 3], gain: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|index| {
        let lifted = gain[index] * (rgb[index] + lift[index] * (1.0 - rgb[index]));
        lifted.signum() * lifted.abs().powf(1.0 / gamma[index].max(MIN_GAMMA))
    })
}

fn shape_rec709_v1(rgb: [f32; 3], grade: &ColorGrade) -> [f32; 3] {
    let saturated = saturate_rec709_v1(rgb, grade.saturation);
    let radians = grade.hue_degrees.to_radians();
    if radians == 0.0 {
        saturated
    } else {
        hue_rotate_rec709_v1(saturated, radians)
    }
}

fn luma_rec709(rgb: [f32; 3]) -> f32 {
    CREATIVE_LUMA_REC709_V1
        .iter()
        .zip(rgb)
        .map(|(weight, channel)| weight * channel)
        .sum()
}

fn saturate_rec709_v1(rgb: [f32; 3], amount: f32) -> [f32; 3] {
    let luma = luma_rec709(rgb);
    rgb.map(|channel| luma + (channel - luma) * amount)
}

fn hue_rotate_rec709_v1(rgb: [f32; 3], radians: f32) -> [f32; 3] {
    let [red, _, blue] = rgb;
    let luma = luma_rec709(rgb);
    let pb = (blue - luma) / PB_SCALE;
    let pr = (red - luma) / PR_SCALE;
    let (sin, cos) = radians.sin_cos();
    let turned_pb = cos * pb + sin * pr;
    let turned_pr = cos * pr - sin * pb;
    [
        luma + PR_SCALE * turned_pr,
        luma + GREEN_FROM_PB * turned_pb + GREEN_FROM_PR * turned_pr,
        luma + PB_SCALE * turned_pb,
    ]
}

fn apply_curve(rgb: [f32; 3], table: &[f32; 256]) -> [f32; 3] {
    rgb.map(|channel| {
        let bounded = channel.clamp(0.0, 1.0);
        let position = bounded * CURVE_STEPS;
        let lower = position as usize;
        let upper = (lower + 1).min(table.len() - 1);
        table[lower] + position.fract() * (table[upper] - table[lower]) + (channel - bounded)
    })
}
