use super::bins::{BINS, DISPLAY, Excursion, bump};
use super::raster::Raster;
use super::sample::{Sample, sample};
use super::signal::{Depth, Signal};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Clipping {
    pub luma: Excursion,
    pub rgb: [Excursion; 3],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Measurement {
    pub signal: Signal,
    pub depth: Depth,
    pub width: usize,
    pub height: usize,
    pub samples: u32,
    pub invalid: u32,
    pub histogram: Vec<u32>,
    pub clipping: Clipping,
    pub raster: Raster,
}

pub fn measure(
    width: usize,
    height: usize,
    signal: Signal,
    depth: Depth,
    rgb: &[[f32; 3]],
) -> Option<Measurement> {
    let pixels = width.checked_mul(height)?;
    if width == 0 || height == 0 || rgb.len() != pixels {
        return None;
    }
    let mut measurement = Measurement {
        signal,
        depth,
        width,
        height,
        samples: 0,
        invalid: 0,
        histogram: vec![0; BINS],
        clipping: Clipping::default(),
        raster: Raster::empty(),
    };
    for (index, pixel) in rgb.iter().enumerate() {
        let column = (index % width) * DISPLAY / width;
        match sample(*pixel, signal) {
            Some(sample) => measurement.record(column, &sample),
            None => measurement.invalid += 1,
        }
    }
    Some(measurement)
}

impl Measurement {
    fn record(&mut self, column: usize, sample: &Sample) {
        self.samples += 1;
        bump(&mut self.histogram, sample.luma.bin());
        sample.luma.tally(&mut self.clipping.luma);
        for (excursion, reading) in self.clipping.rgb.iter_mut().zip(sample.rgb) {
            reading.tally(excursion);
        }
        self.raster.record(column, sample);
    }
}
