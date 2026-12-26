use super::assets::Image;
use super::gl::*;
use crate::render::Lut3d;
use crate::render::grain::{GrainAtlas, LEVELS, TILE};
use std::ffi::c_void;
use std::ptr::null;

pub struct Texture(u32);

impl Texture {
    fn allocate(
        (width, height): (usize, usize),
        format: (i32, u32, u32),
        data: *const c_void,
    ) -> Result<Self, String> {
        let mut name = 0;
        unsafe { glGenTextures(1, &mut name) };
        let texture = Self(name);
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
            return Err("Wrong number of preview pixels".into());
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
            return Err("Invalid LUT dimensions".into());
        }
        Self::allocate(
            (lut.size, lut.size * lut.size),
            (RGB32F, RGB, FLOAT),
            lut.rgb.as_ptr().cast(),
        )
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
            glBindTexture(TEXTURE_2D, self.0);
        }
    }
}

impl Drop for Texture {
    fn drop(&mut self) {
        unsafe { glDeleteTextures(1, &self.0) }
    }
}

pub struct Targets {
    framebuffer: u32,
    textures: Vec<Texture>,
    program_output: Option<Texture>,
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
            program_output: None,
            size: (0, 0),
        })
    }

    pub fn begin(&mut self, size: (usize, usize)) -> Result<(), String> {
        if self.size != size {
            self.textures.clear();
            self.program_output = None;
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
            .ok_or("No free preview texture")?;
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
                self.textures[index].0,
                0,
            );
            if glCheckFramebufferStatus(FRAMEBUFFER) != FRAMEBUFFER_COMPLETE {
                return Err("Incomplete OpenGL ES preview framebuffer".into());
            }
        }
        check("bind preview framebuffer")?;
        Ok(index)
    }

    pub fn program_output(&mut self, index: usize) -> Result<(), String> {
        if self.program_output.is_none() {
            self.program_output = Some(Texture::allocate(
                self.size,
                (RGBA8, RGBA, UNSIGNED_BYTE),
                null(),
            )?);
        }
        let output = self
            .program_output
            .as_ref()
            .ok_or("Missing Program output texture")?;
        let program = self.textures.get(index).ok_or("Missing Program texture")?;
        unsafe {
            glBindFramebuffer(FRAMEBUFFER, self.framebuffer);
            glFramebufferTexture2D(FRAMEBUFFER, COLOR_ATTACHMENT0, TEXTURE_2D, output.0, 0);
            glViewport(0, 0, self.size.0 as i32, self.size.1 as i32);
            if glCheckFramebufferStatus(FRAMEBUFFER) != FRAMEBUFFER_COMPLETE {
                return Err("Incomplete Program output framebuffer".into());
            }
        }
        program.bind(0);
        check("bind Program output framebuffer")
    }

    pub fn release_program_output(&mut self) {
        self.program_output = None;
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
