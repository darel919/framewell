mod direct;
mod ducking;
mod reader;
mod retimed;
mod segment;
mod tone;
mod tracks;

#[cfg(test)]
mod ducking_tests;
#[cfg(test)]
mod retime_tests;
#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod tone_tests;

use crate::media::decode::stream::Source;
use crate::model::{Media, Project, Us};
use ducking::{DuckPlan, HORIZON_US};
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
    ducks: Vec<DuckPlan>,
    curves: Vec<Vec<f32>>,
    covered_to: Us,
    range: (Us, Us),
    frames: i64,
}

impl Mixdown {
    pub fn new(
        project: &Project,
        start_us: Us,
        end_us: Us,
        locate: &dyn Fn(&Media) -> String,
    ) -> Result<Self, String> {
        let plan = segments(project, (start_us, end_us), locate)?;
        Ok(Self {
            segments: plan.segments,
            ducks: plan.ducks,
            curves: Vec::new(),
            covered_to: Us::MIN,
            range: (start_us, end_us),
            frames: frame(end_us - start_us).max(1),
        })
    }

    pub fn frames(&self) -> i64 {
        self.frames
    }

    pub fn uris(&self) -> Vec<String> {
        let mut uris: Vec<String> = self
            .segments
            .iter()
            .filter_map(Segment::uri)
            .map(str::to_owned)
            .collect();
        uris.extend(self.ducks.iter().flat_map(DuckPlan::uris).cloned());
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
        self.prepare(files, start, end)?;
        for segment in &mut self.segments {
            segment.mix(files, start, end, out, &self.curves)?;
        }
        Ok(())
    }

    fn prepare(&mut self, files: &dyn Files, start: i64, end: i64) -> Result<(), String> {
        let needed = (self.range.0 + time(end)).min(self.range.1);
        if self.ducks.is_empty() || needed <= self.covered_to {
            return Ok(());
        }
        let from = self.range.0 + time(start);
        let to = (from + HORIZON_US).max(needed).min(self.range.1);
        self.curves = self
            .ducks
            .iter()
            .map(|plan| plan.curve(files, from, to))
            .collect::<Result<_, _>>()?;
        self.covered_to = to;
        Ok(())
    }
}
