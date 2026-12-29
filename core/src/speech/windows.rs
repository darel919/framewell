pub const SAMPLE_RATE: u32 = 16_000;
pub const WINDOW_SAMPLES: usize = 30 * SAMPLE_RATE as usize;
pub const WINDOW_US: i64 = 30_000_000;
const MIN_TAIL_SAMPLES: usize = SAMPLE_RATE as usize / 2;
const SILENCE_RMS: f32 = 0.003;

pub struct Audio {
    first_us: i64,
    end_us: i64,
    origin_us: Option<i64>,
    skip: u64,
    limit: u64,
    received: u64,
    pending: Vec<f32>,
}

impl Audio {
    pub fn new(first_us: i64, end_us: i64) -> Self {
        Self {
            first_us,
            end_us,
            origin_us: None,
            skip: 0,
            limit: 0,
            received: 0,
            pending: Vec::new(),
        }
    }

    pub fn set_origin(&mut self, origin_us: i64) {
        self.origin_us = Some(origin_us);
        self.skip = samples_between(origin_us, self.first_us);
        self.limit = samples_between(origin_us, self.end_us);
    }

    pub fn push_stereo(&mut self, interleaved: &[f32]) -> Result<(), String> {
        if self.origin_us.is_none() {
            return Err("the audio origin must be set before samples are pushed".to_owned());
        }
        let mono: Vec<f32> = interleaved
            .as_chunks::<2>()
            .0
            .iter()
            .map(|frame| (frame[0] + frame[1]) * 0.5)
            .collect();
        let start = self.skip.saturating_sub(self.received);
        let end = self.limit.saturating_sub(self.received);
        let end = (end as usize).min(mono.len());
        if (start as usize) < end {
            self.pending.extend_from_slice(&mono[start as usize..end]);
        }
        self.received += mono.len() as u64;
        Ok(())
    }

    pub fn processed_us(&self) -> i64 {
        let kept = self.received.min(self.limit).saturating_sub(self.skip);
        self.first_us + kept as i64 * 1_000_000 / i64::from(SAMPLE_RATE)
    }

    pub fn is_complete(&self) -> bool {
        self.origin_us.is_some() && self.received >= self.limit
    }

    pub fn take_window(&mut self, flush: bool) -> Option<Vec<f32>> {
        if self.pending.len() >= WINDOW_SAMPLES {
            return Some(self.pending.drain(..WINDOW_SAMPLES).collect());
        }
        if flush && self.pending.len() >= MIN_TAIL_SAMPLES {
            let mut window = std::mem::take(&mut self.pending);
            window.resize(WINDOW_SAMPLES, 0.0);
            return Some(window);
        }
        None
    }
}

pub fn is_silent(window: &[f32]) -> bool {
    let energy: f32 = window.iter().map(|sample| sample * sample).sum();
    let rms = (energy / window.len().max(1) as f32).sqrt();
    rms < SILENCE_RMS
}

fn samples_between(from_us: i64, to_us: i64) -> u64 {
    let micros = (to_us - from_us).max(0);
    (micros as u64 * u64::from(SAMPLE_RATE)).div_ceil(1_000_000)
}
