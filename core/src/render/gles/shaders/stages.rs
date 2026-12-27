#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Shader {
    Fit,
    Geometry,
    AppleLog2,
    Conversion,
    Key,
    CreativeInput,
    Grade,
    Curve,
    Look,
    Mask,
    Grain,
    Opacity,
    Fade,
    Linearize,
    Transition,
    Composite,
    Present,
    PresentHdr,
}

pub const ALL: [Shader; 18] = [
    Shader::Fit,
    Shader::Geometry,
    Shader::AppleLog2,
    Shader::Conversion,
    Shader::Key,
    Shader::CreativeInput,
    Shader::Grade,
    Shader::Curve,
    Shader::Look,
    Shader::Mask,
    Shader::Grain,
    Shader::Opacity,
    Shader::Fade,
    Shader::Linearize,
    Shader::Transition,
    Shader::Composite,
    Shader::Present,
    Shader::PresentHdr,
];

pub fn asset_sampler(shader: Shader) -> &'static str {
    match shader {
        Shader::Conversion | Shader::Look => "sampler3D",
        _ => "sampler2D",
    }
}

pub fn source(shader: Shader, constants: &str) -> String {
    let colour = match shader {
        Shader::CreativeInput
        | Shader::Linearize
        | Shader::Conversion
        | Shader::Look
        | Shader::Present
        | Shader::PresentHdr => [constants, include_str!("colour.glsl")].concat(),
        _ => String::new(),
    };
    let coordinate = match shader {
        Shader::Geometry | Shader::Mask => include_str!("geometry.glsl"),
        Shader::Fit => {
            "uniform vec2 extent;\nvec2 sourceUv() { return (coordinate().xy / resolution - 0.5) / extent + 0.5; }\n"
        }
        _ => "",
    };
    let body = match shader {
        Shader::Fit | Shader::Geometry => include_str!("sample.glsl"),
        Shader::AppleLog2 => include_str!("log.glsl"),
        Shader::Conversion => concat!(
            "#define CONVERSION\n",
            include_str!("contributor.glsl"),
            include_str!("lut_coordinates.glsl"),
            include_str!("lut.glsl")
        ),
        Shader::Look => concat!(
            "#define LOOK\n",
            include_str!("lut_coordinates.glsl"),
            include_str!("lut.glsl")
        ),
        Shader::Key => include_str!("key.glsl"),
        Shader::CreativeInput => concat!(
            include_str!("contributor.glsl"),
            r#"
vec4 renderPixel() {
    vec4 c = readPixel(previous);
    vec3 code = contributor == 0 ? c.rgb : encode709(creativeLight(c.rgb));
    return vec4(code, c.a);
}
"#
        ),
        Shader::Linearize => concat!(
            include_str!("contributor.glsl"),
            r#"
vec4 renderPixel() {
    vec4 c = readPixel(previous);
    return vec4(to2020 * (decode709(c.rgb) * graphicsWhiteScale), c.a);
}
"#
        ),
        Shader::Grade => concat!(
            include_str!("grade_balance.glsl"),
            include_str!("grade_rec709.glsl"),
            include_str!("grade.glsl")
        ),
        Shader::Curve => include_str!("curve.glsl"),
        Shader::Mask => include_str!("mask.glsl"),
        Shader::Grain => include_str!("grain.glsl"),
        Shader::Opacity | Shader::Fade => {
            "uniform float gain;\nvec4 renderPixel() { vec4 p = readPixel(previous); p.a *= gain; return p; }"
        }
        Shader::Transition => include_str!("transition.glsl"),
        Shader::Composite => include_str!("blend.glsl"),
        Shader::Present => include_str!("present.glsl"),
        Shader::PresentHdr => include_str!("present_hdr.glsl"),
    };
    [&colour, coordinate, body].concat()
}
