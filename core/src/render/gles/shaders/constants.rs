use crate::gamut::{display_p3_to_rec709, rec709_to_rec2020, rec2020_to_rec709};
use crate::transfer_constants::{
    DIFFUSE_WHITE_NITS, HLG_A, HLG_B, HLG_C, HLG_KNEE_NITS, HLG_SYSTEM_GAMMA, LINEAR_SEGMENT_END,
    LINEAR_SLOPE, LUMA_2020, OFFSET, PEAK_NITS, POWER, PQ_C1, PQ_C2, PQ_C3, PQ_M1, PQ_M2,
    PQ_PEAK_NITS, SCALE, SDR_WHITE_NITS, SRGB_OFFSET, SRGB_POWER, SRGB_SCALE, SRGB_SLOPE,
    SRGB_THRESHOLD, V2_DEFAULT_KNEE, WORKING_WHITE_NITS,
};
use crate::transfer_constants::{hlg_extension_slope, pq_extension_slope};
use std::fmt::Write;

pub fn source() -> String {
    let mut glsl = String::new();
    for (name, value) in [
        ("workingWhite", WORKING_WHITE_NITS),
        ("pqExtensionSlope", pq_extension_slope()),
        ("hlgExtensionSlope", hlg_extension_slope()),
        ("sdrWhite", SDR_WHITE_NITS),
        ("diffuseWhite", DIFFUSE_WHITE_NITS),
        ("masterPeak", PEAK_NITS),
        ("pqPeak", PQ_PEAK_NITS),
        ("hlgKnee", HLG_KNEE_NITS),
        ("v2Knee", V2_DEFAULT_KNEE),
        ("pqM1", PQ_M1),
        ("pqM2", PQ_M2),
        ("pqC1", PQ_C1),
        ("pqC2", PQ_C2),
        ("pqC3", PQ_C3),
        ("hlgGamma", HLG_SYSTEM_GAMMA),
        ("hlgA", HLG_A),
        ("hlgB", HLG_B),
        ("hlgC", HLG_C),
        ("rec709Threshold", LINEAR_SEGMENT_END),
        ("rec709Slope", LINEAR_SLOPE),
        ("rec709Power", POWER),
        ("rec709Scale", SCALE),
        ("rec709Offset", OFFSET),
        ("srgbThreshold", SRGB_THRESHOLD),
        ("srgbSlope", SRGB_SLOPE),
        ("srgbOffset", SRGB_OFFSET),
        ("srgbScale", SRGB_SCALE),
        ("srgbPower", SRGB_POWER),
    ] {
        writeln!(glsl, "const float {name} = {value:.16};").expect("write GLSL constant");
    }
    let [r, g, b] = LUMA_2020;
    writeln!(
        glsl,
        "const vec3 luma2020 = vec3({r:.16}, {g:.16}, {b:.16});"
    )
    .expect("write GLSL luma");
    for (name, matrix) in [
        ("to709", rec2020_to_rec709()),
        ("to2020", rec709_to_rec2020()),
        ("p3To709", display_p3_to_rec709()),
    ] {
        let [[a, b, c], [d, e, f], [g, h, i]] = *matrix;
        writeln!(
            glsl,
            "const mat3 {name} = mat3({a:.16}, {d:.16}, {g:.16}, {b:.16}, {e:.16}, {h:.16}, {c:.16}, {f:.16}, {i:.16});"
        )
        .expect("write GLSL matrix");
    }
    glsl.push_str(include_str!("headroom.glsl"));
    glsl
}
