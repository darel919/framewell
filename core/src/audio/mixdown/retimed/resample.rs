use super::map::SourceMap;
use super::window::{Feed, SourceWindow};

#[derive(Default)]
pub(super) struct Resampler {
    position: i64,
}

impl Resampler {
    pub(super) fn fill<F: Feed>(
        &mut self,
        window: &mut SourceWindow<F>,
        map: &mut SourceMap,
        out: &mut [f32],
    ) -> Result<(), String> {
        for stereo in out.as_chunks_mut::<2>().0 {
            let at = map.at(self.position);
            let whole = at.floor();
            let index = whole as i64;
            window.ensure(index + 2)?;
            let fraction = (at - whole) as f32;
            let (low, high) = (window.frame(index), window.frame(index + 1));
            stereo[0] = low[0] + (high[0] - low[0]) * fraction;
            stereo[1] = low[1] + (high[1] - low[1]) * fraction;
            self.position += 1;
        }
        window.release(map.at(self.position).floor() as i64 - 1);
        Ok(())
    }
}
