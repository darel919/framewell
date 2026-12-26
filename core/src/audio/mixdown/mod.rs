mod reader;
mod segment;
mod tracks;

#[cfg(test)]
pub(crate) mod tests;

use crate::media::decode::stream::Source;
use crate::model::{Media, Project, Us};
use segment::{Segment, segments};

pub use tracks::engine_mixes_all;

pub const RATE: i64 = 48_000;
pub const BLOCK: i64 = 1024;

pub fn frame(us: Us) -> i64 {
    (us * RATE + 500_000).div_euclid(1_000_000)
}

pub fn time(index: i64) -> Us {
    index * 1_000_000 / RATE
}

pub trait Files {
    fn pcm(&self, uri: &str, start_us: Us) -> Result<Box<dyn Source + Send>, String>;
}

pub struct Mixdown {
    segments: Vec<Segment>,
    frames: i64,
}

impl Mixdown {
    pub fn new(
        project: &Project,
        start_us: Us,
        end_us: Us,
        locate: &dyn Fn(&Media) -> String,
    ) -> Result<Self, String> {
        Ok(Self {
            segments: segments(project, (start_us, end_us), locate)?,
            frames: frame(end_us - start_us).max(1),
        })
    }

    pub fn frames(&self) -> i64 {
        self.frames
    }

    pub fn uris(&self) -> Vec<String> {
        let mut uris: Vec<String> = self.segments.iter().map(|s| s.uri.clone()).collect();
        uris.sort();
        uris.dedup();
        uris
    }

    pub fn mix(
        &mut self,
        files: &dyn Files,
        start: i64,
        end: i64,
        out: &mut [f32],
    ) -> Result<(), String> {
        for segment in &mut self.segments {
            segment.mix(files, start, end, out)?;
        }
        Ok(())
    }
}
