use crate::model::BlendMode;

pub const VERTEX: &str = r#"#version 300 es
out highp vec2 uv;
void main() {
    uv = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
    gl_Position = vec4(uv * 2.0 - 1.0, 0.0, 1.0);
}
"#;

const HEADER: &str = r#"#version 300 es
precision highp float;
precision highp int;
precision highp usampler2D;
precision highp sampler2D;
precision highp sampler3D;
in vec2 uv;
uniform usampler2D previous;
uniform usampler2D referenceImage;
uniform vec2 resolution;
vec2 coordinate() { return gl_FragCoord.xy; }
vec4 previousAt(ivec2 p) { return uintBitsToFloat(texelFetch(previous, p, 0)); }
vec4 readPixel(usampler2D imageData) {
    return uintBitsToFloat(texelFetch(imageData, ivec2(gl_FragCoord.xy), 0));
}
"#;

const STORE: &str = r#"
layout(location = 0) out highp uvec4 result;
void main() {
    result = floatBitsToUint(renderPixel());
}
"#;

const PRESENT: &str = r#"
layout(location = 0) out vec4 result;
void main() {
    vec4 pixel = uintBitsToFloat(texture(previous, uv));
    result = presentPixel(pixel);
}
"#;

mod stages;
pub use stages::{ALL, Shader};

pub fn blend_index(mode: BlendMode) -> i32 {
    match mode {
        BlendMode::Normal => 0,
        BlendMode::Add => 1,
        BlendMode::Multiply => 2,
        BlendMode::Screen => 3,
        BlendMode::Overlay => 4,
    }
}

pub fn fragment(shader: Shader) -> String {
    let source = stages::source(
        shader,
        include_str!(concat!(env!("OUT_DIR"), "/colour.glsl")),
    );
    let asset = format!("uniform {} asset;\n", stages::asset_sampler(shader));
    let output = if shader == Shader::Present {
        PRESENT
    } else {
        STORE
    };
    [HEADER, &asset, &source, output].concat()
}
