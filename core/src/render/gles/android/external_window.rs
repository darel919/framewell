use super::egl::Window;
use super::gl::*;
use super::monitor::{clear_black, monotonic_us, open_hdr_window, viewport};
use super::program::Program;
use super::uniforms::Uniforms;
use crate::monitor::{HdrTransfer, Picture, Viewport, fit};
use jni::JNIEnv;
use jni::objects::JObject;
use std::ffi::c_void;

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
    rgba: Vec<u8>,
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
            rgba: Vec::new(),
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

    pub fn argb_pixels(
        &mut self,
        pixels: &[i32],
        extent: (i32, i32),
        area: Viewport,
        presentation_time_us: i64,
    ) -> Result<u64, String> {
        let count = argb_count(extent)?;
        if pixels.len() < count {
            return Err("external.sdrFrameLength".into());
        }
        fill_rgba(&mut self.rgba, &pixels[..count])?;
        self.upload_rgba(extent)?;
        self.draw(area, presentation_time_us)
    }

    pub fn argb_fitted(
        &mut self,
        pixels: &[i32],
        extent: (i32, i32),
        presentation_time_us: i64,
    ) -> Result<u64, String> {
        let (target_width, target_height) = self.window.size()?;
        let source_width = u32::try_from(extent.0).map_err(|_| "external.invalidSdrSize")?;
        let source_height = u32::try_from(extent.1).map_err(|_| "external.invalidSdrSize")?;
        let target_width = u32::try_from(target_width).map_err(|_| "external.invalidSdrSize")?;
        let target_height = u32::try_from(target_height).map_err(|_| "external.invalidSdrSize")?;
        let area = fit(
            Picture {
                width: source_width,
                height: source_height,
                pixel_width: 1,
                pixel_height: 1,
                quarter_turns: 0,
            },
            target_width,
            target_height,
        )
        .ok_or("external.invalidSdrSize")?;
        self.argb_pixels(pixels, extent, area, presentation_time_us)
    }

    fn upload_rgba(&mut self, extent: (i32, i32)) -> Result<(), String> {
        let count = argb_count(extent)?;
        let byte_count = count.checked_mul(4).ok_or("external.invalidSdrSize")?;
        if self.rgba.len() != byte_count {
            return Err("external.sdrFrameLength".into());
        }
        let frame = Upload {
            extent,
            stride: extent.0,
            format: RGBA8,
            filter: LINEAR,
            pixel_type: UNSIGNED_BYTE,
            pixels: self.rgba.as_ptr().cast(),
        };
        self.upload(frame)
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

fn argb_count(extent: (i32, i32)) -> Result<usize, String> {
    usize::try_from(extent.0)
        .ok()
        .zip(usize::try_from(extent.1).ok())
        .and_then(|(width, height)| width.checked_mul(height))
        .filter(|count| *count > 0)
        .ok_or_else(|| "external.invalidSdrSize".to_owned())
}

fn fill_rgba(rgba: &mut Vec<u8>, pixels: &[i32]) -> Result<(), String> {
    let byte_count = pixels
        .len()
        .checked_mul(4)
        .ok_or_else(|| "external.invalidSdrSize".to_owned())?;
    if rgba.capacity() < byte_count {
        rgba.try_reserve_exact(byte_count - rgba.len())
            .map_err(|error| error.to_string())?;
    }
    rgba.resize(byte_count, 0);
    for (value, bytes) in pixels.iter().zip(rgba.chunks_exact_mut(4)) {
        let pixel = *value as u32;
        let alpha = (pixel >> 24) & 0xff_u32;
        let premultiply = |shift: u32| (((pixel >> shift) & 0xff_u32) * alpha + 127_u32) / 255_u32;
        bytes.copy_from_slice(&[
            premultiply(16_u32) as u8,
            premultiply(8_u32) as u8,
            premultiply(0_u32) as u8,
            255,
        ]);
    }
    Ok(())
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
