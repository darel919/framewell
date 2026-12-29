use super::assets::Image;
use super::gl::*;
use crate::diagnostics::resources::{Lease, STAGING};
use crate::render::grain::{GrainAtlas, LEVELS, TILE};
use crate::render::{Lut3d, Volume};
use std::ffi::c_void;
use std::ptr::null;
use std::time::{Duration, Instant};

const SCOPE_READBACK_WAIT: Duration = Duration::from_millis(100);
const SCOPE_READBACK_SLICE: Duration = Duration::from_millis(10);

pub struct Texture {
    pub(super) name: u32,
    target: u32,
}

impl Texture {
    pub(super) fn allocate(
        (width, height): (usize, usize),
        format: (i32, u32, u32),
        data: *const c_void,
    ) -> Result<Self, String> {
        let mut name = 0;
        unsafe { glGenTextures(1, &mut name) };
        let texture = Self {
            name,
            target: TEXTURE_2D,
        };
        texture.bind(2);
        unsafe {
            glTexParameteri(TEXTURE_2D, MIN_FILTER, NEAREST);
            glTexParameteri(TEXTURE_2D, MAG_FILTER, NEAREST);
            glTexImage2D(
                TEXTURE_2D,
                0,
                format.0,
                width as i32,
                height as i32,
                0,
                format.1,
                format.2,
                data,
            );
        }
        check("allocate preview texture")?;
        Ok(texture)
    }

    fn volume(edges: [usize; 3], data: *const c_void) -> Result<Self, String> {
        let mut name = 0;
        unsafe { glGenTextures(1, &mut name) };
        let texture = Self {
            name,
            target: TEXTURE_3D,
        };
        texture.bind(2);
        let [width, height, depth] = edges.map(|edge| edge as i32);
        unsafe {
            glTexParameteri(TEXTURE_3D, MIN_FILTER, NEAREST);
            glTexParameteri(TEXTURE_3D, MAG_FILTER, NEAREST);
            glTexImage3D(
                TEXTURE_3D, 0, RGB32F, width, height, depth, 0, RGB, FLOAT, data,
            );
        }
        check("allocate LUT volume")?;
        Ok(texture)
    }

    pub fn unbind_asset() {
        unsafe {
            glActiveTexture(TEXTURE0 + 2);
            glBindTexture(TEXTURE_2D, 0);
        }
    }
}

impl Image for Texture {
    fn source(size: (usize, usize), pixels: &[i32]) -> Result<Self, String> {
        if size.0.checked_mul(size.1) != Some(pixels.len()) {
            return Err("renderer.failed: Wrong number of preview pixels".into());
        }
        Self::allocate(size, (RGBA8, RGBA, UNSIGNED_BYTE), pixels.as_ptr().cast())
    }

    fn decoded(frame: &crate::compositor::Frame) -> Result<Self, String> {
        let size = (frame.width(), frame.height());
        let pixels: Vec<[f32; 4]> = (0..size.1)
            .flat_map(|y| (0..size.0).map(move |x| frame.pixel(x, y)))
            .collect();
        Self::allocate(size, (RGBA32F, RGBA, FLOAT), pixels.as_ptr().cast())
    }

    fn curve(table: &[f32; 256]) -> Result<Self, String> {
        Self::allocate((256, 1), (R32F, RED, FLOAT), table.as_ptr().cast())
    }

    fn lut(lut: &Lut3d) -> Result<Self, String> {
        if !(2..=65).contains(&lut.size) || lut.rgb.len() != lut.size.pow(3) * 3 {
            return Err("renderer.invalid: Invalid LUT dimensions".into());
        }
        let mut reported = 0;
        unsafe { glGetIntegerv(MAX_3D_TEXTURE_SIZE, &mut reported) };
        let volume = Volume::of(lut);
        volume
            .require_limit(usize::try_from(reported).unwrap_or(0))
            .map_err(|reason| {
                format!("renderer.limit: LUT 3D texture exceeds GLES limit {reported}px: {reason}")
            })?;
        let texels = volume.texels(lut);
        Self::volume(volume.extent(), texels.as_ptr().cast())
    }

    fn grain(atlas: &GrainAtlas) -> Result<Self, String> {
        Self::allocate(
            (TILE, TILE * LEVELS),
            (RGB8, RGB, UNSIGNED_BYTE),
            atlas.bytes().as_ptr().cast(),
        )
    }

    fn bind(&self, unit: u32) {
        unsafe {
            glActiveTexture(TEXTURE0 + unit);
            glBindTexture(self.target, self.name);
        }
    }
}

impl Drop for Texture {
    fn drop(&mut self) {
        unsafe { glDeleteTextures(1, &self.name) }
    }
}

pub struct Targets {
    framebuffer: u32,
    textures: Vec<Texture>,
    size: (usize, usize),
}

impl Targets {
    pub fn new() -> Result<Self, String> {
        let mut framebuffer = 0;
        unsafe { glGenFramebuffers(1, &mut framebuffer) };
        check("create preview framebuffer")?;
        Ok(Self {
            framebuffer,
            textures: Vec::new(),
            size: (0, 0),
        })
    }

    pub fn begin(&mut self, size: (usize, usize)) -> Result<(), String> {
        if self.size != size {
            self.textures.clear();
            self.size = size;
        }
        unsafe {
            glBindFramebuffer(FRAMEBUFFER, self.framebuffer);
            glViewport(0, 0, size.0 as i32, size.1 as i32);
        }
        self.target(&[])?;
        unsafe { glClearBufferuiv(COLOR, 0, [0; 4].as_ptr()) };
        check("clear preview")
    }

    pub fn target(&mut self, protected: &[usize]) -> Result<usize, String> {
        let index = (0..=self.textures.len())
            .find(|i| !protected.contains(i))
            .ok_or("renderer.unavailable: No free preview texture")?;
        if index == self.textures.len() {
            let texture =
                Texture::allocate(self.size, (RGBA32UI, RGBA_INTEGER, UNSIGNED_INT), null())?;
            self.textures.push(texture);
        }
        unsafe {
            glFramebufferTexture2D(
                FRAMEBUFFER,
                COLOR_ATTACHMENT0,
                TEXTURE_2D,
                self.textures[index].name,
                0,
            );
            if glCheckFramebufferStatus(FRAMEBUFFER) != FRAMEBUFFER_COMPLETE {
                return Err("renderer.incomplete: Incomplete OpenGL ES preview framebuffer".into());
            }
        }
        check("bind preview framebuffer")?;
        Ok(index)
    }

    pub(super) fn copy_program(
        &self,
        index: usize,
        target: u32,
        framebuffer: u32,
    ) -> Result<(), String> {
        let source = self
            .textures
            .get(index)
            .ok_or("renderer.missing: Missing Program texture")?;
        let (width, height) = (self.size.0 as i32, self.size.1 as i32);
        unsafe {
            glBindFramebuffer(READ_FRAMEBUFFER, self.framebuffer);
            glFramebufferTexture2D(
                READ_FRAMEBUFFER,
                COLOR_ATTACHMENT0,
                TEXTURE_2D,
                source.name,
                0,
            );
            glBindFramebuffer(DRAW_FRAMEBUFFER, framebuffer);
            glFramebufferTexture2D(DRAW_FRAMEBUFFER, COLOR_ATTACHMENT0, TEXTURE_2D, target, 0);
            let complete = glCheckFramebufferStatus(DRAW_FRAMEBUFFER) == FRAMEBUFFER_COMPLETE;
            if complete {
                glBlitFramebuffer(
                    0,
                    0,
                    width,
                    height,
                    0,
                    0,
                    width,
                    height,
                    COLOR_BUFFER_BIT,
                    NEAREST as u32,
                );
            }
            glBindFramebuffer(FRAMEBUFFER, 0);
            if !complete {
                return Err("renderer.incomplete: Incomplete shared Program framebuffer".into());
            }
        }
        check("copy Program texture for external output")
    }

    pub fn composite(&self, index: usize) -> Result<Vec<[f32; 4]>, String> {
        let count = self
            .size
            .0
            .checked_mul(self.size.1)
            .ok_or("renderer.invalid: Invalid scope readback dimensions")?;
        let words = count
            .checked_mul(4)
            .ok_or("renderer.invalid: Invalid scope readback size")?;
        let texture = self
            .textures
            .get(index)
            .ok_or("renderer.missing: Missing scope texture")?;
        let width = i32::try_from(self.size.0).map_err(|error| error.to_string())?;
        let height = i32::try_from(self.size.1).map_err(|error| error.to_string())?;
        unsafe {
            glBindFramebuffer(FRAMEBUFFER, self.framebuffer);
            glFramebufferTexture2D(FRAMEBUFFER, COLOR_ATTACHMENT0, TEXTURE_2D, texture.name, 0);
            glViewport(0, 0, width, height);
            if glCheckFramebufferStatus(FRAMEBUFFER) != FRAMEBUFFER_COMPLETE {
                return Err("renderer.incomplete: Incomplete scope framebuffer".into());
            }
        }
        check("bind scope framebuffer")?;
        let data = read_scope_pixels(width, height, words)?;
        scope_frame(self.size, data)
    }

    pub fn inputs(&self, previous: usize, reference: usize) {
        self.textures[previous].bind(0);
        self.textures[reference].bind(1);
    }

    pub fn window(&self, index: usize, (width, height): (i32, i32)) {
        unsafe {
            glBindFramebuffer(FRAMEBUFFER, 0);
            glViewport(0, 0, width, height);
        }
        self.textures[index].bind(0);
    }
}

fn read_scope_pixels(width: i32, height: i32, words: usize) -> Result<Vec<u32>, String> {
    let bytes = words
        .checked_mul(std::mem::size_of::<u32>())
        .ok_or("renderer.invalid: Invalid scope readback size")?;
    let bytes = isize::try_from(bytes).map_err(|error| error.to_string())?;
    let buffer = PixelPackBuffer::new(bytes)?;
    unsafe {
        glBindBuffer(PIXEL_PACK_BUFFER, buffer.0);
        glReadPixels(
            0,
            0,
            width,
            height,
            RGBA_INTEGER,
            UNSIGNED_INT,
            std::ptr::null_mut(),
        );
    }
    check("queue mastered scope pixel readback")?;
    let fence = Fence::new()?;
    unsafe { glFlush() };
    fence.wait()?;
    copy_scope_pixels(bytes, words)
}

fn copy_scope_pixels(bytes: isize, words: usize) -> Result<Vec<u32>, String> {
    let mapped = unsafe { glMapBufferRange(PIXEL_PACK_BUFFER, 0, bytes, MAP_READ_BIT) };
    if mapped.is_null() {
        check("map mastered scope pixel readback")?;
        return Err("renderer.failed: Could not map mastered scope pixel readback".into());
    }
    let data = unsafe { std::slice::from_raw_parts(mapped.cast::<u32>(), words) };
    let mut pixels = Vec::new();
    let copy = (|| {
        pixels
            .try_reserve_exact(data.len())
            .map_err(|error| error.to_string())?;
        pixels.extend_from_slice(data);
        Ok::<(), String>(())
    })();
    let unmapped = unsafe { glUnmapBuffer(PIXEL_PACK_BUFFER) };
    check("unmap mastered scope pixel readback")?;
    copy?;
    if unmapped == 0 {
        return Err("renderer.failed: Mastered scope pixel readback was corrupted".into());
    }
    Ok(pixels)
}

fn scope_frame(size: (usize, usize), words: Vec<u32>) -> Result<Vec<[f32; 4]>, String> {
    let count = size
        .0
        .checked_mul(size.1)
        .ok_or("renderer.invalid: Invalid scope readback dimensions")?;
    let expected = count
        .checked_mul(4)
        .ok_or("renderer.invalid: Invalid scope readback size")?;
    let row_words = size
        .0
        .checked_mul(4)
        .ok_or("renderer.invalid: Invalid scope readback row size")?;
    if size.0 == 0 || size.1 == 0 || words.len() != expected {
        return Err("renderer.invalid: Invalid scope pixel data".into());
    }
    let mut frame = Vec::<[f32; 4]>::new();
    frame
        .try_reserve_exact(count)
        .map_err(|error| error.to_string())?;
    for row in words.chunks_exact(row_words).rev() {
        for pixel in row.chunks_exact(4) {
            let pixel: [u32; 4] = pixel
                .try_into()
                .map_err(|_| "renderer.invalid: Invalid scope pixel data")?;
            frame.push(pixel.map(f32::from_bits));
        }
    }
    Ok(frame)
}

struct PixelPackBuffer(u32, Option<Lease>);

impl PixelPackBuffer {
    fn new(bytes: isize) -> Result<Self, String> {
        let mut name = 0;
        unsafe { glGenBuffers(1, &mut name) };
        if name == 0 {
            return Err("renderer.failed: Could not create mastered scope pixel buffer".into());
        }
        let mut buffer = Self(name, None);
        unsafe {
            glBindBuffer(PIXEL_PACK_BUFFER, name);
            glBufferData(PIXEL_PACK_BUFFER, bytes, null(), STREAM_READ);
        }
        check("allocate mastered scope pixel buffer")?;
        buffer.1 = Some(STAGING.acquire(bytes.unsigned_abs() as u64));
        Ok(buffer)
    }
}

impl Drop for PixelPackBuffer {
    fn drop(&mut self) {
        unsafe {
            glBindBuffer(PIXEL_PACK_BUFFER, 0);
            glDeleteBuffers(1, &self.0);
        }
    }
}

struct Fence(*mut c_void);

impl Fence {
    fn new() -> Result<Self, String> {
        let sync = unsafe { glFenceSync(SYNC_GPU_COMMANDS_COMPLETE, 0) };
        if sync.is_null() {
            return Err("renderer.failed: Could not create mastered scope readback fence".into());
        }
        let fence = Self(sync);
        check("create mastered scope readback fence")?;
        Ok(fence)
    }

    fn wait(&self) -> Result<(), String> {
        let start = Instant::now();
        loop {
            let remaining = SCOPE_READBACK_WAIT.saturating_sub(start.elapsed());
            if remaining.is_zero() {
                return Err("renderer.timeout: Mastered scope pixel readback timed out".into());
            }
            let timeout = remaining.min(SCOPE_READBACK_SLICE).as_nanos() as u64;
            match unsafe { glClientWaitSync(self.0, 0, timeout) } {
                ALREADY_SIGNALED | CONDITION_SATISFIED => return Ok(()),
                TIMEOUT_EXPIRED => {}
                WAIT_FAILED => {
                    return Err(
                        "renderer.failed: Mastered scope pixel readback fence failed".into(),
                    );
                }
                _ => {
                    return Err(
                        "renderer.failed: Mastered scope pixel readback returned an unknown fence status".into(),
                    );
                }
            }
        }
    }
}

impl Drop for Fence {
    fn drop(&mut self) {
        unsafe { glDeleteSync(self.0) }
    }
}
