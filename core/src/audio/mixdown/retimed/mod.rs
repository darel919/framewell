mod map;
mod resample;
mod stretch;
mod window;

#[cfg(test)]
mod tests;

use super::BLOCK;
use map::SourceMap;
use resample::Resampler;
use stretch::Stretcher;

pub(super) use map::Integral;
pub(super) use window::Feed;
use window::SourceWindow;

enum Engine {
    Resample(Resampler),
    Stretch(Box<Stretcher>),
}

pub(super) struct Retimer<F> {
    window: SourceWindow<F>,
    map: SourceMap,
    engine: Engine,
    position: i64,
}

impl<F: Feed> Retimer<F> {
    pub(super) fn new(
        feed: F,
        skip_samples: usize,
        integral: Integral,
        preserve_pitch: bool,
    ) -> Self {
        Self {
            window: SourceWindow::new(feed, skip_samples),
            map: SourceMap::new(integral),
            engine: if preserve_pitch {
                Engine::Stretch(Box::new(Stretcher::new()))
            } else {
                Engine::Resample(Resampler::default())
            },
            position: 0,
        }
    }

    pub(super) fn fill(&mut self, out: &mut [f32]) -> Result<(), String> {
        match &mut self.engine {
            Engine::Resample(engine) => engine.fill(&mut self.window, &mut self.map, out)?,
            Engine::Stretch(engine) => engine.fill(&mut self.window, &mut self.map, out)?,
        }
        self.position += (out.len() / 2) as i64;
        self.check_source()
    }

    fn check_source(&mut self) -> Result<(), String> {
        if !self.window.ended() {
            return Ok(());
        }
        if self.window.end() == 0 {
            return Err("The selected audio clip decoded no samples".into());
        }
        let wanted = self.map.at(self.position);
        if wanted - self.window.end() as f64 > (BLOCK * 3) as f64 {
            return Err("Audio ended before the selected clip".into());
        }
        Ok(())
    }
}
