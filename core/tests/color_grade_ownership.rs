use framewell_core::color::hdr::Hdr;
use framewell_core::model::LutColourSpace;
use framewell_core::render::gles::shaders::{self, Shader};
use framewell_core::render::working_space::working_spaces;

const CLIP_SHADER_SOURCE: &str =
    include_str!("../../app/src/main/java/app/framewell/render/visual/ClipShaderSource.kt");

const RUST_OWNED_CLIP_TRANSFORMS: [&str; 6] = [
    "vec3 decodeLog(vec3 code)",
    "vec3 rollOff(vec3 linear)",
    "vec3 rec709Oetf(vec3 linear)",
    "vec3 logToRec709(vec3 code)",
    "vec3 suppressSpill(vec3 rgb",
    "vec3 applyLut(vec3 c)",
];

#[test]
fn kotlin_clip_shader_delegates_grade_math_to_rust_owned_shader_sources() {
    assert!(CLIP_SHADER_SOURCE.contains("vec3 graded = grade(rgb);"));
    assert!(CLIP_SHADER_SOURCE.contains("source = logToRec709(source);"));
    for definition in [
        "vec3 grade(vec3",
        "vec3 saturateRec709V1(",
        "vec3 hueRotateRec709V1(",
        "float luma = dot(",
        "float pb = ",
        "float pr = ",
    ] {
        assert!(
            !CLIP_SHADER_SOURCE.contains(definition),
            "Kotlin clip shader must not define grade math: {definition}"
        );
    }
    for definition in RUST_OWNED_CLIP_TRANSFORMS {
        assert!(
            !CLIP_SHADER_SOURCE.contains(definition),
            "Kotlin clip shader must not define colour transform: {definition}"
        );
    }

    let native = shaders::fragment(Shader::Grade);
    assert!(native.contains("saturateRec709V1"));
    assert!(native.contains("hueRotateRec709V1"));

    for timeline in [None, Some(Hdr::Pq), Some(Hdr::Hlg)] {
        let spaces = working_spaces(timeline, LutColourSpace::Rec709);
        assert!(spaces.hdr.contains("vec3 grade(vec3 c)"));
        assert!(
            spaces
                .hdr
                .contains("gradeSaturation(balanced, LUMA, uSaturation)")
        );
        assert!(spaces.hdr.contains("hueRotate(saturated, uHue)"));
        for definition in RUST_OWNED_CLIP_TRANSFORMS {
            assert!(
                spaces.sdr.contains(definition),
                "SDR space lacks {definition}"
            );
            assert!(
                spaces.hdr.contains(definition),
                "HDR space lacks {definition}"
            );
        }
    }
}
