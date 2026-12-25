//! GPU layer compositor. It runs the same blend equations as `render::blend` in a GLES 2
//! fragment shader, so `render::composite` is the reference for its output.
//!
//! Pixels move through 8-bit RGBA textures. The shader does its maths in float, so each
//! layer adds up to half a step of rounding (1/510) per channel. Float targets are not
//! required, because GLES 2 does not guarantee them.

mod egl;

use super::composite::Layer;
use crate::model::BlendMode;
use egl::EglContext;
use glow::HasContext;
use std::fmt;

pub use egl::EglError;

const VERTEX_SHADER: &str = r#"
attribute vec2 aPosition;
varying vec2 vUv;
void main() {
    vUv = aPosition * 0.5 + 0.5;
    gl_Position = vec4(aPosition, 0.0, 1.0);
}
"#;

const FRAGMENT_SHADER: &str = r#"
precision highp float;
varying vec2 vUv;
uniform sampler2D uBackdrop;
uniform sampler2D uSource;
uniform int uMode;
uniform float uOpacity;

float blendChannel(int mode, float cb, float cs) {
    if (mode == 1) return min(1.0, cb + cs);
    if (mode == 2) return cb * cs;
    if (mode == 3) return cb + cs - cb * cs;
    if (mode == 4) {
        if (cb <= 0.5) return 2.0 * cb * cs;
        return 1.0 - 2.0 * (1.0 - cb) * (1.0 - cs);
    }
    return cs;
}

void main() {
    vec4 backdrop = texture2D(uBackdrop, vUv);
    vec4 source = texture2D(uSource, vUv);
    float ab = clamp(backdrop.a, 0.0, 1.0);
    float as = clamp(source.a * uOpacity, 0.0, 1.0);
    float ar = as + ab - as * ab;
    if (ar <= 0.0) {
        gl_FragColor = vec4(0.0);
        return;
    }
    vec3 cb = backdrop.rgb;
    vec3 cs = source.rgb;
    vec3 blended = vec3(
        blendChannel(uMode, cb.r, cs.r),
        blendChannel(uMode, cb.g, cs.g),
        blendChannel(uMode, cb.b, cs.b)
    );
    vec3 premultiplied = (1.0 - ab) * as * cs + (1.0 - as) * ab * cb + as * ab * blended;
    gl_FragColor = vec4(clamp(premultiplied / ar, 0.0, 1.0), ar);
}
"#;

#[derive(Debug)]
pub enum GpuError {
    Egl(EglError),
    Gl(String),
    SizeMismatch {
        layer: usize,
        expected: usize,
        actual: usize,
    },
}

impl fmt::Display for GpuError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Egl(error) => write!(formatter, "{error}"),
            Self::Gl(detail) => write!(formatter, "GL error: {detail}"),
            Self::SizeMismatch {
                layer,
                expected,
                actual,
            } => write!(
                formatter,
                "layer {layer} has {actual} pixels, expected {expected}"
            ),
        }
    }
}

impl std::error::Error for GpuError {}

impl From<EglError> for GpuError {
    fn from(error: EglError) -> Self {
        Self::Egl(error)
    }
}

fn mode_index(mode: BlendMode) -> i32 {
    match mode {
        BlendMode::Normal => 0,
        BlendMode::Add => 1,
        BlendMode::Multiply => 2,
        BlendMode::Screen => 3,
        BlendMode::Overlay => 4,
    }
}

/// One offscreen GLES context with a compiled blend program and two float-free ping-pong targets.
pub struct GpuCompositor {
    gl: glow::Context,
    _egl: EglContext,
    program: glow::Program,
    quad: glow::Buffer,
    width: i32,
    height: i32,
}

impl GpuCompositor {
    pub fn new(width: usize, height: usize) -> Result<Self, GpuError> {
        let egl = EglContext::surfaceless()?;
        let gl = unsafe { glow::Context::from_loader_function(|name| egl.proc_address(name)) };
        let program = unsafe { build_program(&gl)? };
        let quad = unsafe { create_quad(&gl)? };
        Ok(Self {
            gl,
            _egl: egl,
            program,
            quad,
            width: width as i32,
            height: height as i32,
        })
    }

    /// Composites `layers` (bottom first) and returns straight RGBA8 pixels, row-major.
    pub fn composite(&self, layers: &[Layer<'_>]) -> Result<Vec<[u8; 4]>, GpuError> {
        self._egl.make_current().map_err(GpuError::Egl)?;
        let expected = (self.width * self.height) as usize;
        for (index, layer) in layers.iter().enumerate() {
            if layer.pixels.len() != expected {
                return Err(GpuError::SizeMismatch {
                    layer: index,
                    expected,
                    actual: layer.pixels.len(),
                });
            }
        }
        unsafe { self.run(layers) }
    }

    unsafe fn run(&self, layers: &[Layer<'_>]) -> Result<Vec<[u8; 4]>, GpuError> {
        let gl = &self.gl;
        let (w, h) = (self.width, self.height);
        let zeros = vec![0u8; (w * h * 4) as usize];
        let mut current = unsafe { target(gl, w, h, Some(&zeros))? };
        let mut spare = unsafe { target(gl, w, h, None)? };
        let outcome = (|| unsafe {
            gl.use_program(Some(self.program));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.quad));
            let position = gl
                .get_attrib_location(self.program, "aPosition")
                .ok_or_else(|| GpuError::Gl("aPosition missing".to_owned()))?;
            gl.enable_vertex_attrib_array(position);
            gl.vertex_attrib_pointer_f32(position, 2, glow::FLOAT, false, 0, 0);
            gl.viewport(0, 0, w, h);
            let backdrop_loc = gl.get_uniform_location(self.program, "uBackdrop");
            let source_loc = gl.get_uniform_location(self.program, "uSource");
            let mode_loc = gl.get_uniform_location(self.program, "uMode");
            let opacity_loc = gl.get_uniform_location(self.program, "uOpacity");
            gl.uniform_1_i32(backdrop_loc.as_ref(), 0);
            gl.uniform_1_i32(source_loc.as_ref(), 1);
            for layer in layers {
                let bytes = to_bytes(layer.pixels);
                let source = target(gl, w, h, Some(&bytes))?;
                gl.active_texture(glow::TEXTURE0);
                gl.bind_texture(glow::TEXTURE_2D, Some(current.texture));
                gl.active_texture(glow::TEXTURE1);
                gl.bind_texture(glow::TEXTURE_2D, Some(source.texture));
                gl.uniform_1_i32(mode_loc.as_ref(), mode_index(layer.blend));
                gl.uniform_1_f32(opacity_loc.as_ref(), layer.opacity.clamp(0.0, 1.0));
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(spare.framebuffer));
                gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
                check(gl, "draw")?;
                gl.delete_texture(source.texture);
                gl.delete_framebuffer(source.framebuffer);
                std::mem::swap(&mut current, &mut spare);
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(current.framebuffer));
            let mut pixels = vec![0u8; (w * h * 4) as usize];
            gl.read_pixels(
                0,
                0,
                w,
                h,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelPackData::Slice(Some(&mut pixels)),
            );
            check(gl, "read_pixels")?;
            Ok(pixels.as_chunks::<4>().0.to_vec())
        })();
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.delete_texture(current.texture);
            gl.delete_framebuffer(current.framebuffer);
            gl.delete_texture(spare.texture);
            gl.delete_framebuffer(spare.framebuffer);
        }
        outcome
    }
}

impl Drop for GpuCompositor {
    fn drop(&mut self) {
        unsafe {
            self.gl.delete_program(self.program);
            self.gl.delete_buffer(self.quad);
        }
    }
}

struct Target {
    texture: glow::Texture,
    framebuffer: glow::Framebuffer,
}

unsafe fn target(
    gl: &glow::Context,
    w: i32,
    h: i32,
    pixels: Option<&[u8]>,
) -> Result<Target, GpuError> {
    unsafe {
        let texture = gl.create_texture().map_err(GpuError::Gl)?;
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MIN_FILTER,
            glow::NEAREST as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MAG_FILTER,
            glow::NEAREST as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_WRAP_S,
            glow::CLAMP_TO_EDGE as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_WRAP_T,
            glow::CLAMP_TO_EDGE as i32,
        );
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGBA as i32,
            w,
            h,
            0,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(pixels),
        );
        check(gl, "tex_image_2d")?;
        let framebuffer = gl.create_framebuffer().map_err(GpuError::Gl)?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(framebuffer));
        gl.framebuffer_texture_2d(
            glow::FRAMEBUFFER,
            glow::COLOR_ATTACHMENT0,
            glow::TEXTURE_2D,
            Some(texture),
            0,
        );
        if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE {
            return Err(GpuError::Gl("framebuffer incomplete".to_owned()));
        }
        Ok(Target {
            texture,
            framebuffer,
        })
    }
}

unsafe fn build_program(gl: &glow::Context) -> Result<glow::Program, GpuError> {
    unsafe {
        let vertex = compile(gl, glow::VERTEX_SHADER, VERTEX_SHADER)?;
        let fragment = compile(gl, glow::FRAGMENT_SHADER, FRAGMENT_SHADER)?;
        let program = gl.create_program().map_err(GpuError::Gl)?;
        gl.attach_shader(program, vertex);
        gl.attach_shader(program, fragment);
        gl.link_program(program);
        let linked = gl.get_program_link_status(program);
        let log = gl.get_program_info_log(program);
        gl.delete_shader(vertex);
        gl.delete_shader(fragment);
        if !linked {
            gl.delete_program(program);
            return Err(GpuError::Gl(format!("link: {log}")));
        }
        Ok(program)
    }
}

unsafe fn compile(gl: &glow::Context, kind: u32, source: &str) -> Result<glow::Shader, GpuError> {
    unsafe {
        let shader = gl.create_shader(kind).map_err(GpuError::Gl)?;
        gl.shader_source(shader, source);
        gl.compile_shader(shader);
        if !gl.get_shader_compile_status(shader) {
            let log = gl.get_shader_info_log(shader);
            gl.delete_shader(shader);
            return Err(GpuError::Gl(format!("compile: {log}")));
        }
        Ok(shader)
    }
}

unsafe fn create_quad(gl: &glow::Context) -> Result<glow::Buffer, GpuError> {
    unsafe {
        let vertices: [f32; 8] = [-1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0];
        let bytes: Vec<u8> = vertices.iter().flat_map(|v| v.to_ne_bytes()).collect();
        let buffer = gl.create_buffer().map_err(GpuError::Gl)?;
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &bytes, glow::STATIC_DRAW);
        Ok(buffer)
    }
}

fn to_bytes(pixels: &[[f32; 4]]) -> Vec<u8> {
    pixels
        .iter()
        .flat_map(|p| p.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8))
        .collect()
}

unsafe fn check(gl: &glow::Context, step: &str) -> Result<(), GpuError> {
    let code = unsafe { gl.get_error() };
    if code == glow::NO_ERROR {
        Ok(())
    } else {
        Err(GpuError::Gl(format!("{step}: 0x{code:x}")))
    }
}
