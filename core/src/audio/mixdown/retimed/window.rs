pub(in crate::audio::mixdown) trait Feed {
    fn next(&mut self) -> Result<Option<Vec<f32>>, String>;
}

const COMPACT_FRAMES: usize = 4096;

pub(in crate::audio::mixdown) struct SourceWindow<F> {
    feed: F,
    samples: Vec<f32>,
    first: i64,
    skip: usize,
    ended: bool,
}

impl<F: Feed> SourceWindow<F> {
    pub(super) fn new(feed: F, skip_samples: usize) -> Self {
        Self {
            feed,
            samples: Vec::new(),
            first: 0,
            skip: skip_samples,
            ended: false,
        }
    }

    pub(super) fn ended(&self) -> bool {
        self.ended
    }

    pub(super) fn end(&self) -> i64 {
        self.first + (self.samples.len() / 2) as i64
    }

    pub(super) fn ensure(&mut self, end: i64) -> Result<(), String> {
        while !self.ended && self.end() < end {
            match self.feed.next()? {
                None => self.ended = true,
                Some(chunk) => self.push(&chunk),
            }
        }
        Ok(())
    }

    pub(super) fn frame(&self, index: i64) -> [f32; 2] {
        let at = index - self.first;
        if at < 0 {
            return [0.0; 2];
        }
        match self.samples.get(at as usize * 2..at as usize * 2 + 2) {
            Some(pair) => [pair[0], pair[1]],
            None => [0.0; 2],
        }
    }

    pub(super) fn mono(&self, first: i64, count: usize) -> Vec<f32> {
        (0..count as i64)
            .map(|offset| {
                let frame = self.frame(first + offset);
                (frame[0] + frame[1]) * 0.5
            })
            .collect()
    }

    pub(super) fn release(&mut self, before: i64) {
        let frames = self.samples.len() / 2;
        let drop = (before - self.first).clamp(0, frames as i64) as usize;
        if drop >= COMPACT_FRAMES {
            self.samples.drain(..drop * 2);
            self.first += drop as i64;
        }
    }

    fn push(&mut self, chunk: &[f32]) {
        let drop = self.skip.min(chunk.len());
        self.skip -= drop;
        self.samples.extend_from_slice(&chunk[drop..]);
    }
}
