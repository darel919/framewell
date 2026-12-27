use super::egl::Window;
use super::gl::*;
use super::monitor::{clear_black, monotonic_us, open_hdr_window, viewport};
use super::program::Program;
use super::uniforms::Uniforms;
use crate::monitor::{HdrTransfer, Viewport};
use jni::JNIEnv;
use jni::objects::JObject;
use std::ffi::c_void;
use std::ptr::null_mut;

const RGB10_A2: i32 = 0x8059;
const UNSIGNED_INT_2_10_10_10_REV: u32 = 0x8368;
const UNPACK_ROW_LENGTH: u32 = 0x0CF2;
const LINEAR: i32 = 0x2601;

const COPY: &str = r"#version 300 es
precision highp float;
uniform highp sampler2D sourceImage;
in vec2 uv;
out vec4 result;
void main() {
    result = vec4(texture(sourceImage, vec2(uv.x, 1.0 - uv.y)).rgb, 1.0);
}
";

const PATTERN: &str = r"#version 300 es
precision highp float;
uniform vec2 extent;
in vec2 uv;
out vec4 result;
void main() {
    vec2 edge = min(uv, 1.0 - uv) * extent;
    float scale = length(1.0 / extent);
    float diagonal = min(abs(uv.x - uv.y), abs(uv.x + uv.y - 1.0)) / scale;
    float white = float(min(edge.x, edge.y) < 4.0 || diagonal < 2.0);
    result = vec4(vec3(white), 1.0);
}
";

pub(crate) struct ExternalWindow {
    copy: Option<Program>,
    pattern: Option<Program>,
    image: u32,
    window: Window,
    transfer: Option<HdrTransfer>,
}

impl ExternalWindow {
    pub fn open(
        env: &JNIEnv,
        surface: &JObject,
        transfer: Option<HdrTransfer>,
    ) -> Result<Self, String> {
        let window = match transfer {
            Some(hdr) => open_hdr_window(env, surface, hdr)?,
            None => Window::open(env, surface)?,
        };
        window.sync_to_display();
        Ok(Self {
            copy: None,
            pattern: None,
            image: 0,
            window,
            transfer,
        })
    }

    pub fn transfer(&self) -> Option<HdrTransfer> {
        self.transfer
    }

    pub fn slate(&mut self, pattern: bool, area: Option<Viewport>) -> Result<u64, String> {
        slate(
            &self.window,
            &mut self.pattern,
            self.transfer,
            pattern,
            area,
        )
    }

    pub fn hdr(
        &mut self,
        extent: (i32, i32),
        area: Viewport,
        pixels: &[i32],
        presentation_time_us: i64,
    ) -> Result<u64, String> {
        let count = usize::try_from(extent.0)
            .ok()
            .zip(usize::try_from(extent.1).ok())
            .and_then(|(width, height)| width.checked_mul(height));
        if pixels.is_empty() || count != Some(pixels.len()) {
            return Err("external.invalidHdrSize".into());
        }
        let frame = Upload {
            extent,
            stride: 0,
            format: RGB10_A2,
            filter: NEAREST,
            pixel_type: UNSIGNED_INT_2_10_10_10_REV,
            pixels: pixels.as_ptr().cast(),
        };
        self.upload(frame)?;
        self.draw(area, presentation_time_us)
    }

    pub fn bitmap(
        &mut self,
        env: &JNIEnv,
        bitmap: &JObject,
        area: Viewport,
        presentation_time_us: i64,
    ) -> Result<u64, String> {
        let bitmap = Bitmap::lock(env, bitmap)?;
        let frame = Upload {
            extent: (bitmap.width, bitmap.height),
            stride: bitmap.stride,
            format: RGBA8,
            filter: LINEAR,
            pixel_type: UNSIGNED_BYTE,
            pixels: bitmap.pixels,
        };
        self.upload(frame)?;
        drop(bitmap);
        self.draw(area, presentation_time_us)
    }

    fn upload(&mut self, frame: Upload) -> Result<(), String> {
        if self.image == 0 {
            unsafe { glGenTextures(1, &mut self.image) };
        }
        frame.upload(self.image)
    }

    fn draw(&mut self, area: Viewport, presentation_time_us: i64) -> Result<u64, String> {
        let (width, height) = self.window.size()?;
        let (x, y, w, h) = viewport(area, width, height)?;
        clear_black();
        unsafe { glViewport(x, y, w, h) };
        let program = bind(&mut self.copy, COPY)?;
        program.integer(c"sourceImage", 0);
        program.draw()?;
        self.submit(presentation_time_us)
    }

    fn submit(&self, presentation_time_us: i64) -> Result<u64, String> {
        submit(&self.window, self.transfer, presentation_time_us)
    }
}

impl Drop for ExternalWindow {
    fn drop(&mut self) {
        unsafe { glDeleteTextures(1, &self.image) };
    }
}

pub(super) fn slate(
    window: &Window,
    program: &mut Option<Program>,
    transfer: Option<HdrTransfer>,
    pattern: bool,
    area: Option<Viewport>,
) -> Result<u64, String> {
    unsafe { glClearBufferfv(COLOR, 0, [0.0, 0.0, 0.0, 1.0].as_ptr()) };
    if pattern {
        let (width, height) = window.size()?;
        let area = area.unwrap_or(Viewport {
            x: 0,
            y: 0,
            width: width as u32,
            height: height as u32,
        });
        let (x, y, w, h) = viewport(area, width, height)?;
        unsafe { glViewport(x, y, w, h) };
        let program = bind(program, PATTERN)?;
        program.pair(c"extent", [w as f32, h as f32]);
        program.draw()?;
    }
    let presentation_time_us = i64::try_from(monotonic_us()).map_err(|error| error.to_string())?;
    submit(window, transfer, presentation_time_us)
}

fn submit(
    window: &Window,
    transfer: Option<HdrTransfer>,
    presentation_time_us: i64,
) -> Result<u64, String> {
    check("draw external Program")?;
    window.present_at(presentation_time_us)?;
    if let Some(transfer) = transfer {
        window.confirm_hdr(transfer)?;
    }
    Ok(monotonic_us())
}

fn bind<'a>(slot: &'a mut Option<Program>, shader: &str) -> Result<&'a Program, String> {
    if slot.is_none() {
        *slot = Some(Program::link(shader)?);
    }
    let program = slot
        .as_ref()
        .ok_or("renderer.missing: Missing external presentation shader")?;
    program.use_program();
    Ok(program)
}

struct Upload {
    extent: (i32, i32),
    stride: i32,
    format: i32,
    filter: i32,
    pixel_type: u32,
    pixels: *const c_void,
}

impl Upload {
    fn upload(self, name: u32) -> Result<(), String> {
        unsafe {
            glActiveTexture(TEXTURE0);
            glBindTexture(TEXTURE_2D, name);
            glTexParameteri(TEXTURE_2D, MIN_FILTER, self.filter);
            glTexParameteri(TEXTURE_2D, MAG_FILTER, self.filter);
            glPixelStorei(UNPACK_ROW_LENGTH, self.stride);
            glTexImage2D(
                TEXTURE_2D,
                0,
                self.format,
                self.extent.0,
                self.extent.1,
                0,
                RGBA,
                self.pixel_type,
                self.pixels,
            );
            glPixelStorei(UNPACK_ROW_LENGTH, 0);
        }
        check("upload external Program")
    }
}

#[repr(C)]
#[derive(Default)]
struct BitmapInfo {
    width: u32,
    height: u32,
    stride: u32,
    format: i32,
    flags: u32,
}

#[link(name = "jnigraphics")]
unsafe extern "C" {
    fn AndroidBitmap_getInfo(
        env: *mut jni::sys::JNIEnv,
        bitmap: jni::sys::jobject,
        info: *mut BitmapInfo,
    ) -> i32;
    fn AndroidBitmap_lockPixels(
        env: *mut jni::sys::JNIEnv,
        bitmap: jni::sys::jobject,
        pixels: *mut *mut c_void,
    ) -> i32;
    fn AndroidBitmap_unlockPixels(env: *mut jni::sys::JNIEnv, bitmap: jni::sys::jobject) -> i32;
}

struct Bitmap {
    env: *mut jni::sys::JNIEnv,
    bitmap: jni::sys::jobject,
    pixels: *mut c_void,
    width: i32,
    height: i32,
    stride: i32,
}

impl Bitmap {
    fn lock(env: &JNIEnv, bitmap: &JObject) -> Result<Self, String> {
        let env = env.get_raw();
        let bitmap = bitmap.as_raw();
        let mut info = BitmapInfo::default();
        if unsafe { AndroidBitmap_getInfo(env, bitmap, &mut info) } != 0
            || info.format != 1
            || !info.stride.is_multiple_of(4)
            || info.width == 0
            || info.height == 0
            || info.stride / 4 < info.width
        {
            return Err(
                "renderer.unsupported: External SDR Program requires an RGBA8 software bitmap"
                    .into(),
            );
        }
        let height = i32::try_from(info.height).map_err(|error| error.to_string())?;
        let mut pixels = null_mut();
        if unsafe { AndroidBitmap_lockPixels(env, bitmap, &mut pixels) } != 0 {
            return Err("renderer.failed: Could not lock external Program bitmap".into());
        }
        let locked = Self {
            env,
            bitmap,
            pixels,
            width: info.width as i32,
            height,
            stride: (info.stride / 4) as i32,
        };
        if locked.pixels.is_null() {
            return Err("renderer.failed: External Program bitmap has no pixels".into());
        }
        Ok(locked)
    }
}

impl Drop for Bitmap {
    fn drop(&mut self) {
        unsafe { AndroidBitmap_unlockPixels(self.env, self.bitmap) };
    }
}
