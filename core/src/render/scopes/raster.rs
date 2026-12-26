use super::bins::{DISPLAY, bump, display_of};
use super::sample::Sample;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Raster {
    pub waveform: Vec<u32>,
    pub luminance: Vec<u32>,
    pub parade: Vec<u32>,
    pub vectorscope: Vec<u32>,
}

impl Raster {
    pub fn empty() -> Self {
        Self {
            waveform: vec![0; DISPLAY * DISPLAY],
            luminance: vec![0; DISPLAY * DISPLAY],
            parade: vec![0; 3 * DISPLAY * DISPLAY],
            vectorscope: vec![0; DISPLAY * DISPLAY],
        }
    }

    pub fn record(&mut self, column: usize, sample: &Sample) {
        bump(
            &mut self.waveform,
            column * DISPLAY + display_of(sample.luma.bin()),
        );
        if let Some(nits) = sample.nits {
            bump(
                &mut self.luminance,
                column * DISPLAY + display_of(nits.bin()),
            );
        }
        for (channel, reading) in sample.rgb.iter().enumerate() {
            let index = (channel * DISPLAY + column) * DISPLAY + display_of(reading.bin());
            bump(&mut self.parade, index);
        }
        let [cb, cr] = sample.chroma;
        bump(
            &mut self.vectorscope,
            display_of(cb) * DISPLAY + display_of(cr),
        );
    }
}
