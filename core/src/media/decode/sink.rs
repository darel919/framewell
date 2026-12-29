use crate::audio::{envelope_db, waveform_peaks};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Continue,
    Done,
}

pub trait Sink: Send {
    fn accept(&mut self, stereo: &[f32]) -> Flow;

    fn take(&mut self) -> Vec<f32> {
        Vec::new()
    }

    fn finish(&mut self) -> Vec<f32>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameWindow {
    pub first: i64,
    pub end: i64,
}

impl FrameWindow {
    pub const ALL: Self = Self {
        first: 0,
        end: i64::MAX,
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Measure {
    Peaks,
    Decibels { sample_rate: u32, window_ms: u32 },
}

impl Measure {
    fn analyze(self, mono: &[f32], block: usize) -> Vec<f32> {
        match self {
            Self::Peaks => waveform_peaks(mono, block),
            Self::Decibels {
                sample_rate,
                window_ms,
            } => envelope_db(mono, sample_rate.max(1), window_ms.max(1)),
        }
    }
}

pub struct MonoBlocks {
    block: usize,
    measure: Measure,
    carry: Vec<f32>,
    values: Vec<f32>,
}

impl MonoBlocks {
    pub fn new(block: usize, measure: Measure) -> Self {
        Self {
            block: block.max(1),
            measure,
            carry: Vec::new(),
            values: Vec::new(),
        }
    }

    pub fn push(&mut self, mono: &[f32]) {
        self.carry.extend_from_slice(mono);
        let usable = self.carry.len() - self.carry.len() % self.block;
        if usable == 0 {
            return;
        }
        let values = self.measure.analyze(&self.carry[..usable], self.block);
        self.values.extend(values);
        self.carry.drain(..usable);
    }

    pub fn finish(&mut self) -> Vec<f32> {
        if !self.carry.is_empty() {
            let values = self.measure.analyze(&self.carry, self.block);
            self.values.extend(values);
            self.carry.clear();
        }
        std::mem::take(&mut self.values)
    }
}

pub struct MeterSink {
    window: FrameWindow,
    position: i64,
    blocks: MonoBlocks,
}

impl MeterSink {
    pub fn new(window: FrameWindow, origin_frame: i64, block: usize, measure: Measure) -> Self {
        Self {
            window,
            position: origin_frame,
            blocks: MonoBlocks::new(block, measure),
        }
    }
}

impl Sink for MeterSink {
    fn accept(&mut self, stereo: &[f32]) -> Flow {
        let frames = (stereo.len() / 2) as i64;
        let from = (self.window.first - self.position).clamp(0, frames);
        let to = (self.window.end - self.position).clamp(0, frames);
        if to > from {
            let kept = &stereo[from as usize * 2..to as usize * 2];
            self.blocks.push(&mono_of(kept));
        }
        self.position += frames;
        flow_after(self.position >= self.window.end)
    }

    fn finish(&mut self) -> Vec<f32> {
        self.blocks.finish()
    }
}

pub struct SampleSink {
    start_frame: i64,
    end_frame: i64,
    mono: bool,
    seen: i64,
    samples: Vec<f32>,
}

impl SampleSink {
    pub fn new(start_frame: i64, end_frame: i64, mono: bool) -> Self {
        Self {
            start_frame,
            end_frame,
            mono,
            seen: 0,
            samples: Vec::new(),
        }
    }

    fn keep(&mut self, absolute: i64, frame: &[f32]) {
        if absolute < self.start_frame || absolute >= self.end_frame {
            return;
        }
        if self.mono {
            self.samples.push((frame[0] + frame[1]) * 0.5);
        } else {
            self.samples.extend_from_slice(frame);
        }
    }
}

impl Sink for SampleSink {
    fn accept(&mut self, stereo: &[f32]) -> Flow {
        for (offset, frame) in stereo.as_chunks::<2>().0.iter().enumerate() {
            self.keep(self.seen + offset as i64, frame);
        }
        self.seen += (stereo.len() / 2) as i64;
        flow_after(self.seen >= self.end_frame)
    }

    fn finish(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.samples)
    }
}

#[derive(Default)]
pub struct ChunkSink {
    pending: Vec<f32>,
}

impl Sink for ChunkSink {
    fn accept(&mut self, stereo: &[f32]) -> Flow {
        self.pending.extend_from_slice(stereo);
        Flow::Continue
    }

    fn take(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.pending)
    }

    fn finish(&mut self) -> Vec<f32> {
        self.take()
    }
}

fn mono_of(stereo: &[f32]) -> Vec<f32> {
    stereo
        .as_chunks::<2>()
        .0
        .iter()
        .map(|frame| (frame[0] + frame[1]) * 0.5)
        .collect()
}

fn flow_after(finished: bool) -> Flow {
    if finished { Flow::Done } else { Flow::Continue }
}
