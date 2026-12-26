use super::map::SourceMap;
use super::window::{Feed, SourceWindow};
use std::collections::VecDeque;
use std::f64::consts::TAU;

const HOP: usize = 768;
const SPAN: usize = HOP * 2;
const TOLERANCE: i64 = 384;
const STRIDE: usize = 2;

pub(super) struct Stretcher {
    shape: Vec<f32>,
    tail: Vec<f32>,
    previous: Option<i64>,
    frame: i64,
    ready: VecDeque<f32>,
}

impl Stretcher {
    pub(super) fn new() -> Self {
        Self {
            shape: (0..SPAN)
                .map(|i| (0.5 - 0.5 * (TAU * i as f64 / SPAN as f64).cos()) as f32)
                .collect(),
            tail: vec![0.0; HOP * 2],
            previous: None,
            frame: -1,
            ready: VecDeque::new(),
        }
    }

    pub(super) fn fill<F: Feed>(
        &mut self,
        window: &mut SourceWindow<F>,
        map: &mut SourceMap,
        out: &mut [f32],
    ) -> Result<(), String> {
        let mut done = 0;
        while done < out.len() {
            if self.ready.is_empty() {
                self.advance(window, map)?;
            }
            let take = self.ready.len().min(out.len() - done);
            for (slot, value) in out[done..done + take]
                .iter_mut()
                .zip(self.ready.drain(..take))
            {
                *slot = value;
            }
            done += take;
        }
        Ok(())
    }

    fn advance<F: Feed>(
        &mut self,
        window: &mut SourceWindow<F>,
        map: &mut SourceMap,
    ) -> Result<(), String> {
        let centre = map.at((self.frame + 1) * HOP as i64).round() as i64;
        let nominal = centre - HOP as i64;
        let start = self.choose(window, nominal)?;
        window.ensure(start + SPAN as i64)?;
        self.blend(window, start);
        self.previous = Some(start);
        self.frame += 1;
        Ok(())
    }

    fn choose<F: Feed>(&self, window: &mut SourceWindow<F>, nominal: i64) -> Result<i64, String> {
        let Some(previous) = self.previous else {
            return Ok(nominal);
        };
        let reference = previous + HOP as i64;
        window.release(reference.min(nominal - TOLERANCE) - 1);
        let lowest = nominal - TOLERANCE;
        let reach = (reference + HOP as i64).max(nominal + TOLERANCE + SPAN as i64);
        window.ensure(reach)?;
        let target = window.mono(reference, HOP);
        let field = window.mono(lowest, HOP + 2 * TOLERANCE as usize);
        let mut best = (score(&target, &field, TOLERANCE as usize), nominal);
        for shift in (0..=2 * TOLERANCE).filter(|&shift| shift != TOLERANCE) {
            let candidate = score(&target, &field, shift as usize);
            if candidate > best.0 {
                best = (candidate, lowest + shift);
            }
        }
        Ok(best.1)
    }

    fn blend<F: Feed>(&mut self, window: &SourceWindow<F>, start: i64) {
        let mut shaped = Vec::with_capacity(SPAN * 2);
        for (index, weight) in self.shape.iter().enumerate() {
            let frame = window.frame(start + index as i64);
            shaped.push(frame[0] * weight);
            shaped.push(frame[1] * weight);
        }
        if self.frame >= 0 {
            self.ready
                .extend(self.tail.iter().zip(&shaped).map(|(old, new)| old + new));
        }
        self.tail = shaped.split_off(HOP * 2);
    }
}

fn score(target: &[f32], field: &[f32], shift: usize) -> f32 {
    let (mut dot, mut energy) = (0.0f32, 0.0f32);
    for index in (0..target.len()).step_by(STRIDE) {
        let value = field[shift + index];
        dot += target[index] * value;
        energy += value * value;
    }
    dot / (energy.sqrt() + 1e-6)
}
