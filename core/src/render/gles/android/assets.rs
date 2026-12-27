use super::uniforms::Uniforms;
use crate::model::Clip;
use crate::render::curve_lut;
use crate::render::grain::GrainAtlas;
use crate::render::plan::colour::{InputStage, input_stage, look_intensity};
use crate::render::{Tiling, parse_cube};
use std::fs;
use std::os::unix::fs::MetadataExt;

#[derive(Clone, Copy, PartialEq, Eq)]
struct FileStamp {
    inode: u64,
    bytes: u64,
    modified: (i64, i64),
    changed: (i64, i64),
}

fn stamp(path: &str) -> Result<FileStamp, String> {
    let data = fs::metadata(path).map_err(|e| e.to_string())?;
    Ok(FileStamp {
        inode: data.ino(),
        bytes: data.len(),
        modified: (data.mtime(), data.mtime_nsec()),
        changed: (data.ctime(), data.ctime_nsec()),
    })
}

struct Cube<T> {
    path: String,
    stamp: Option<FileStamp>,
    domain: crate::render::LutDomain,
    size: usize,
    texture: T,
}

pub struct Assets<T> {
    pub curve: Option<T>,
    cube: Option<Cube<T>>,
    pub grain: Option<T>,
}

impl<T> Default for Assets<T> {
    fn default() -> Self {
        Self {
            curve: None,
            cube: None,
            grain: None,
        }
    }
}

pub trait Image: Sized {
    fn source(size: (usize, usize), pixels: &[i32]) -> Result<Self, String>;
    fn decoded(frame: &crate::compositor::Frame) -> Result<Self, String>;
    fn curve(table: &[f32; 256]) -> Result<Self, String>;
    fn grain(atlas: &GrainAtlas) -> Result<Self, String>;
    fn lut(lut: &crate::render::Lut3d) -> Result<Self, String>;
    fn bind(&self, unit: u32);
}

impl<T: Image> Assets<T> {
    pub fn preload(&mut self, lut: &crate::render::Lut3d) -> Result<(), String> {
        self.cube = Some(Cube {
            path: String::new(),
            stamp: None,
            domain: lut.domain,
            size: lut.size,
            texture: T::lut(lut)?,
        });
        Ok(())
    }

    pub fn cube(&self) -> Option<&T> {
        self.cube.as_ref().map(|cube| &cube.texture)
    }

    pub fn curve(&mut self, clip: &Clip) -> Result<(), String> {
        let texture = T::curve(&curve_lut(&clip.color.curve))?;
        self.curve = Some(texture);
        Ok(())
    }

    pub fn grain(&mut self) -> Result<(), String> {
        if let Some(texture) = &self.grain {
            texture.bind(2);
        } else {
            self.grain = Some(T::grain(GrainAtlas::shared())?);
        }
        Ok(())
    }

    pub fn lut(&mut self, program: &impl Uniforms, clip: &Clip) -> Result<(), String> {
        let path = clip
            .lut_path
            .as_deref()
            .ok_or("renderer.missing: Missing LUT path")?;
        let current = if path.is_empty() {
            None
        } else {
            Some(stamp(path)?)
        };
        let cube = match &self.cube {
            Some(cube) if cube.path == path && cube.stamp == current => cube,
            _ => {
                let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
                let lut = parse_cube(&text).map_err(|e| e.to_string())?;
                self.cube.insert(Cube {
                    path: path.to_owned(),
                    stamp: current,
                    domain: lut.domain,
                    size: lut.size,
                    texture: T::lut(&lut)?,
                })
            }
        };
        let intensity = match input_stage(clip) {
            InputStage::ConversionLut => 1.0,
            _ => look_intensity(clip.lut_kind, clip.lut_intensity),
        };
        cube.texture.bind(2);
        program.triple(c"domainMin", cube.domain.min);
        program.triple(c"domainMax", cube.domain.max);
        program.integer(c"lutSize", cube.size as i32);
        program.integer(c"lutColumns", Tiling::of(cube.size).columns as i32);
        program.scalar(c"intensity", intensity);
        Ok(())
    }
}
