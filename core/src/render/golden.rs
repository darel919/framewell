#[cfg(target_os = "android")]
mod report;
pub mod scenes;
#[cfg(target_os = "android")]
pub use report::run;

use std::path::Path;

const REFERENCES: &[(&str, &str)] = &[
    (
        "blend_add",
        include_str!("../../tests/golden/blend_add.txt"),
    ),
    (
        "blend_multiply",
        include_str!("../../tests/golden/blend_multiply.txt"),
    ),
    (
        "blend_normal",
        include_str!("../../tests/golden/blend_normal.txt"),
    ),
    (
        "blend_overlay",
        include_str!("../../tests/golden/blend_overlay.txt"),
    ),
    (
        "blend_screen",
        include_str!("../../tests/golden/blend_screen.txt"),
    ),
    (
        "chroma_key_green",
        include_str!("../../tests/golden/chroma_key_green.txt"),
    ),
    (
        "grade_auto_then_manual",
        include_str!("../../tests/golden/grade_auto_then_manual.txt"),
    ),
    (
        "grade_curve_knot",
        include_str!("../../tests/golden/grade_curve_knot.txt"),
    ),
    (
        "grade_hue_rotation_180",
        include_str!("../../tests/golden/grade_hue_rotation_180.txt"),
    ),
    (
        "grade_lift_gamma_gain",
        include_str!("../../tests/golden/grade_lift_gamma_gain.txt"),
    ),
    (
        "grade_lightness_quarter",
        include_str!("../../tests/golden/grade_lightness_quarter.txt"),
    ),
    (
        "grade_saturation_half",
        include_str!("../../tests/golden/grade_saturation_half.txt"),
    ),
    (
        "layers_opacity_stack",
        include_str!("../../tests/golden/layers_opacity_stack.txt"),
    ),
    (
        "lut_intensity_full",
        include_str!("../../tests/golden/lut_intensity_full.txt"),
    ),
    (
        "lut_intensity_zero",
        include_str!("../../tests/golden/lut_intensity_zero.txt"),
    ),
    (
        "mask_rectangle",
        include_str!("../../tests/golden/mask_rectangle.txt"),
    ),
    (
        "mask_rectangle_inverted",
        include_str!("../../tests/golden/mask_rectangle_inverted.txt"),
    ),
    (
        "transition_cross_dissolve_midpoint",
        include_str!("../../tests/golden/transition_cross_dissolve_midpoint.txt"),
    ),
    (
        "transition_fade_from_black_midpoint",
        include_str!("../../tests/golden/transition_fade_from_black_midpoint.txt"),
    ),
    (
        "transition_out_wipe_midpoint",
        include_str!("../../tests/golden/transition_out_wipe_midpoint.txt"),
    ),
    (
        "transition_wipe_midpoint",
        include_str!("../../tests/golden/transition_wipe_midpoint.txt"),
    ),
];

pub fn names() -> impl Iterator<Item = &'static str> {
    REFERENCES.iter().map(|(name, _)| *name)
}

pub fn compare_file(name: &str, path: &Path) -> Result<(), String> {
    let bytes = std::fs::read(path)
        .map_err(|error| format!("{name}: cannot read {}: {error}", path.display()))?;
    compare(name, &bytes).map_err(|error| format!("{}: {error}", path.display()))
}

struct Reference {
    width: usize,
    tolerance: u8,
    pixels: Vec<[u8; 4]>,
}

pub fn compare(name: &str, capture: &[u8]) -> Result<(), String> {
    let reference = reference(name)?;
    let length = reference.pixels.len() * 4;
    if capture.len() != length {
        return Err(format!(
            "{name}: capture has {} bytes, expected {length}",
            capture.len()
        ));
    }
    for (index, (actual, expected)) in capture
        .as_chunks::<4>()
        .0
        .iter()
        .zip(reference.pixels)
        .enumerate()
    {
        if actual
            .iter()
            .zip(expected)
            .any(|(a, b)| a.abs_diff(b) > reference.tolerance)
        {
            return Err(format!(
                "{name}: pixel ({}, {}) captured {actual:?}, expected {expected:?}, tolerance {}",
                index % reference.width,
                index / reference.width,
                reference.tolerance
            ));
        }
    }
    Ok(())
}

fn reference(name: &str) -> Result<Reference, String> {
    let text = REFERENCES
        .iter()
        .find(|(candidate, _)| *candidate == name)
        .map(|(_, text)| *text)
        .ok_or_else(|| format!("unknown golden case: {name}"))?;
    let mut lines = text.lines();
    let (width, height, tolerance) = header(name, lines.next().unwrap_or_default())?;
    let expected = lines
        .flat_map(str::split_whitespace)
        .map(|token| {
            if token.len() != 8 {
                return Err(format!("{name}: invalid reference pixel"));
            }
            u32::from_str_radix(token, 16)
                .map(u32::to_be_bytes)
                .map_err(|_| format!("{name}: invalid reference pixel"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let count = width
        .checked_mul(height)
        .filter(|count| *count > 0)
        .ok_or_else(|| format!("{name}: invalid dimensions"))?;
    if expected.len() != count {
        return Err(format!("{name}: invalid reference length"));
    }
    count
        .checked_mul(4)
        .ok_or_else(|| format!("{name}: invalid dimensions"))?;
    Ok(Reference {
        width,
        tolerance,
        pixels: expected,
    })
}

fn header(name: &str, line: &str) -> Result<(usize, usize, u8), String> {
    let fields: Vec<_> = line.split_whitespace().collect();
    let [
        "framewell-golden",
        found,
        width,
        height,
        "tolerance",
        tolerance,
    ] = fields.as_slice()
    else {
        return Err(format!("{name}: malformed reference header"));
    };
    if *found != name {
        return Err(format!("{name}: reference name mismatch"));
    }
    Ok((
        width
            .parse()
            .map_err(|_| format!("{name}: invalid width"))?,
        height
            .parse()
            .map_err(|_| format!("{name}: invalid height"))?,
        tolerance
            .parse()
            .map_err(|_| format!("{name}: invalid tolerance"))?,
    ))
}
