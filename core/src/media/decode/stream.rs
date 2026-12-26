use super::downmix::Downmix;
use super::format::{Layout, samples_from_bytes};
use super::resample::Resampler;

pub enum Event {
    Format(Layout),
    Frames(Vec<u8>),
    End,
}

pub trait Source {
    fn origin_us(&self) -> i64;
    fn next_event(&mut self) -> Result<Event, String>;
}

impl<S: Source + ?Sized> Source for Box<S> {
    fn origin_us(&self) -> i64 {
        (**self).origin_us()
    }

    fn next_event(&mut self) -> Result<Event, String> {
        (**self).next_event()
    }
}

pub struct Stream<S> {
    source: S,
    target_rate: u32,
    conversion: Option<Conversion>,
}

struct Conversion {
    layout: Layout,
    downmix: Downmix,
    resampler: Resampler,
}

impl<S: Source> Stream<S> {
    pub fn new(source: S, target_rate: u32) -> Self {
        Self {
            source,
            target_rate,
            conversion: None,
        }
    }

    pub fn origin_us(&self) -> i64 {
        self.source.origin_us()
    }

    pub fn next_chunk(&mut self) -> Result<Option<Vec<f32>>, String> {
        match self.source.next_event()? {
            Event::End => Ok(None),
            Event::Format(layout) => {
                self.conversion = Some(Conversion::new(layout, self.target_rate)?);
                Ok(Some(Vec::new()))
            }
            Event::Frames(bytes) => {
                let conversion = self
                    .conversion
                    .as_mut()
                    .ok_or("Decoded audio arrived before its format")?;
                conversion.convert(&bytes).map(Some)
            }
        }
    }
}

impl Conversion {
    fn new(layout: Layout, target_rate: u32) -> Result<Self, String> {
        Ok(Self {
            downmix: Downmix::for_channels(layout.channels)?,
            resampler: Resampler::new(layout.rate, target_rate),
            layout,
        })
    }

    fn convert(&mut self, bytes: &[u8]) -> Result<Vec<f32>, String> {
        let samples = samples_from_bytes(bytes, self.layout.encoding)?;
        let stereo = self.downmix.to_stereo(&samples);
        Ok(self.resampler.process(stereo))
    }
}
