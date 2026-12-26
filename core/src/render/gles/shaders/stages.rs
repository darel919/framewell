#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Shader {
    Fit,
    Geometry,
    AppleLog2,
    Conversion,
    Key,
    Grade,
    Curve,
    Look,
    Mask,
    Grain,
    Opacity,
    Fade,
    Transition,
    Composite,
    Present,
}

pub const ALL: [Shader; 15] = [
    Shader::Fit,
    Shader::Geometry,
    Shader::AppleLog2,
    Shader::Conversion,
    Shader::Key,
    Shader::Grade,
    Shader::Curve,
    Shader::Look,
    Shader::Mask,
    Shader::Grain,
    Shader::Opacity,
    Shader::Fade,
    Shader::Transition,
    Shader::Composite,
    Shader::Present,
];

pub fn source(shader: Shader) -> String {
    let coordinate = match shader {
        Shader::Geometry | Shader::Mask => include_str!("geometry.glsl"),
        Shader::Fit => {
            "uniform vec2 extent;\nvec2 sourceUv() { return (gl_FragCoord.xy / resolution - 0.5) / extent + 0.5; }\n"
        }
        _ => "",
    };
    let body = match shader {
        Shader::Fit | Shader::Geometry => include_str!("sample.glsl"),
        Shader::AppleLog2 => include_str!("log.glsl"),
        Shader::Conversion | Shader::Look => include_str!("lut.glsl"),
        Shader::Key => include_str!("key.glsl"),
        Shader::Grade => include_str!("grade.glsl"),
        Shader::Curve => include_str!("curve.glsl"),
        Shader::Mask => include_str!("mask.glsl"),
        Shader::Grain => include_str!("grain.glsl"),
        Shader::Opacity | Shader::Fade => {
            "uniform float gain;\nvec4 renderPixel() { vec4 p = readPixel(previous); p.a *= gain; return p; }"
        }
        Shader::Transition => include_str!("transition.glsl"),
        Shader::Composite => include_str!("blend.glsl"),
        Shader::Present => "",
    };
    [coordinate, body].concat()
}
