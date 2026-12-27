use super::egl::Window;
use super::gl::*;
use super::program::Program;
use super::uniforms::Uniforms;
use crate::color::master::Master;
use crate::compositor::Domain;
use crate::monitor::{HdrTransfer, Viewport};
use jni::JNIEnv;
use jni::objects::JObject;
use std::ffi::c_long;

const RGB10_A2: i32 = 0x8059;
const UNSIGNED_INT_2_10_10_10_REV: u32 = 0x8368;

const HDR_HEADER: &str = r"#version 300 es
precision highp float;
precision highp int;
precision highp usampler2D;
uniform usampler2D previous;
in vec2 uv;
out vec4 result;
vec4 readPixel(usampler2D sourceImage) {
    return uintBitsToFloat(texture(sourceImage, uv));
}
";

const PACKED_BODY: &str = r"
void main() {
    uint packedWord = hdrWord(readPixel(previous));
    uvec4 bytes = (uvec4(packedWord) >> uvec4(0u, 8u, 16u, 24u)) & 255u;
    result = vec4(bytes) / 255.0;
}
";

const WINDOW_BODY: &str = r"
void main() {
    result = renderPixel();
}
";

const COPY: &str = r"#version 300 es
precision highp float;
uniform sampler2D sourceImage;
in vec2 uv;
out vec4 result;
void main() {
    result = vec4(texture(sourceImage, uv).rgb, 1.0);
}
";

#[derive(Default)]
pub(super) struct Capture {
    packed: Option<Program>,
    window: Option<Program>,
}

impl Capture {
    pub fn draw(&mut self, domain: Domain, transfer: HdrTransfer) -> Result<(), String> {
        check_mastered(domain, transfer)?;
        draw_hdr(&mut self.packed, PACKED_BODY, transfer)
    }

    pub fn present(&mut self, domain: Domain, transfer: HdrTransfer) -> Result<(), String> {
        check_mastered(domain, transfer)?;
        draw_hdr(&mut self.window, WINDOW_BODY, transfer)
    }
}

fn check_mastered(domain: Domain, transfer: HdrTransfer) -> Result<(), String> {
    match (domain, transfer) {
        (Domain::Mastered(Master::Pq), HdrTransfer::Pq)
        | (Domain::Mastered(Master::Hlg), HdrTransfer::Hlg) => Ok(()),
        _ => Err("The Program composite does not match the requested HDR transfer".into()),
    }
}

fn draw_hdr(slot: &mut Option<Program>, body: &str, transfer: HdrTransfer) -> Result<(), String> {
    if slot.is_none() {
        *slot = Some(Program::link(&hdr_shader(body))?);
    }
    let program = slot.as_ref().ok_or("Missing HDR shader")?;
    program.use_program();
    program.integer(c"previous", 0);
    program.integer(c"hdrTransfer", transfer as i32);
    unsafe { glDisable(DITHER) };
    let drawn = program.draw();
    unsafe { glEnable(DITHER) };
    drawn
}

fn hdr_shader(body: &str) -> String {
    [
        HDR_HEADER,
        include_str!(concat!(env!("OUT_DIR"), "/colour.glsl")),
        include_str!("../shaders/colour.glsl"),
        include_str!("../shaders/present_hdr.glsl"),
        body,
    ]
    .concat()
}

pub(crate) fn open_hdr_window(
    env: &JNIEnv,
    surface: &JObject,
    transfer: HdrTransfer,
) -> Result<Window, String> {
    let window = Window::hdr(env, surface, transfer)?;
    clear_black();
    check("clear HDR surface")?;
    window.present()?;
    window.confirm_hdr(transfer)?;
    Ok(window)
}

pub(crate) struct HdrWindow {
    program: Program,
    image: u32,
    window: Window,
    transfer: HdrTransfer,
}

impl HdrWindow {
    pub fn open(env: &JNIEnv, surface: &JObject, transfer: HdrTransfer) -> Result<Self, String> {
        let window = open_hdr_window(env, surface, transfer)?;
        let program = Program::link(COPY)?;
        let mut image = 0;
        unsafe { glGenTextures(1, &mut image) };
        let sink = Self {
            program,
            image,
            window,
            transfer,
        };
        check("create external HDR texture")?;
        Ok(sink)
    }

    pub fn present(
        &self,
        extent: (i32, i32),
        viewport: Viewport,
        pixels: &[i32],
    ) -> Result<(), String> {
        let (width, height) = extent;
        let (dst_width, dst_height) = self.window.size()?;
        let fits = viewport
            .x
            .checked_add(viewport.width)
            .is_some_and(|x| x <= dst_width as u32)
            && viewport
                .y
                .checked_add(viewport.height)
                .is_some_and(|y| y <= dst_height as u32);
        if width <= 0
            || height <= 0
            || dst_width <= 0
            || dst_height <= 0
            || !fits
            || (width as usize).checked_mul(height as usize) != Some(pixels.len())
        {
            return Err("External HDR frame dimensions do not match the available surface".into());
        }
        self.window.confirm_hdr(self.transfer)?;
        self.upload(extent, pixels);
        clear_black();
        unsafe {
            glViewport(
                viewport.x as i32,
                dst_height - (viewport.y + viewport.height) as i32,
                viewport.width as i32,
                viewport.height as i32,
            );
        }
        self.program.use_program();
        self.program.integer(c"sourceImage", 0);
        self.program.draw()?;
        self.window.present()?;
        self.window.confirm_hdr(self.transfer)
    }

    fn upload(&self, (width, height): (i32, i32), pixels: &[i32]) {
        unsafe {
            glActiveTexture(TEXTURE0);
            glBindTexture(TEXTURE_2D, self.image);
            glTexParameteri(TEXTURE_2D, MIN_FILTER, NEAREST);
            glTexParameteri(TEXTURE_2D, MAG_FILTER, NEAREST);
            glTexImage2D(
                TEXTURE_2D,
                0,
                RGB10_A2,
                width,
                height,
                0,
                RGBA,
                UNSIGNED_INT_2_10_10_10_REV,
                pixels.as_ptr().cast(),
            );
        }
    }
}

impl Drop for HdrWindow {
    fn drop(&mut self) {
        unsafe { glDeleteTextures(1, &self.image) };
    }
}

fn clear_black() {
    unsafe {
        glDisable(DITHER);
        glClearBufferfv(COLOR, 0, [0.0, 0.0, 0.0, 1.0].as_ptr());
    }
}

#[repr(C)]
struct Timespec {
    seconds: c_long,
    nanoseconds: c_long,
}

unsafe extern "C" {
    fn clock_gettime(clock: i32, time: *mut Timespec) -> i32;
}

pub(crate) fn monotonic_us() -> u64 {
    const MONOTONIC: i32 = 1;
    let mut time = Timespec {
        seconds: 0,
        nanoseconds: 0,
    };
    if unsafe { clock_gettime(MONOTONIC, &mut time) } != 0 {
        return 0;
    }
    (time.seconds as u64).saturating_mul(1_000_000) + time.nanoseconds as u64 / 1_000
}
