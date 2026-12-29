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

pub(super) const HDR_HEADER: &str = r"#version 300 es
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

const WINDOW_BODY: &str = r"
void main() {
    result = renderPixel();
}
";

#[derive(Default)]
pub(super) struct Capture {
    window: Option<Program>,
}

impl Capture {
    pub fn present(&mut self, domain: Domain, transfer: HdrTransfer) -> Result<(), String> {
        check_mastered(domain, transfer)?;
        draw_hdr(&mut self.window, WINDOW_BODY, transfer)
    }
}

fn check_mastered(domain: Domain, transfer: HdrTransfer) -> Result<(), String> {
    match (domain, transfer) {
        (Domain::Mastered(Master::Pq), HdrTransfer::Pq)
        | (Domain::Mastered(Master::Hlg), HdrTransfer::Hlg) => Ok(()),
        _ => Err(
            "renderer.hdr: The Program composite does not match the requested HDR transfer".into(),
        ),
    }
}

fn draw_hdr(slot: &mut Option<Program>, body: &str, transfer: HdrTransfer) -> Result<(), String> {
    if slot.is_none() {
        *slot = Some(Program::link(&hdr_shader(body))?);
    }
    let program = slot
        .as_ref()
        .ok_or("renderer.missing: Missing HDR shader")?;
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

pub(super) fn viewport(
    area: Viewport,
    width: i32,
    height: i32,
) -> Result<(i32, i32, i32, i32), String> {
    if width <= 0
        || height <= 0
        || area.width == 0
        || area.height == 0
        || area.x.saturating_add(area.width) > width as u32
        || area.y.saturating_add(area.height) > height as u32
    {
        return Err("renderer.limit: The Program viewport exceeds the external surface".into());
    }
    Ok((
        area.x as i32,
        height - (area.y + area.height) as i32,
        area.width as i32,
        area.height as i32,
    ))
}

pub(super) fn clear_black() {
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
