pub struct Resampler {
    passthrough: bool,
    step: f64,
    buffered: Vec<f32>,
    cursor: f64,
}

impl Resampler {
    pub fn new(source_rate: u32, target_rate: u32) -> Self {
        Self {
            passthrough: source_rate == target_rate,
            step: f64::from(source_rate) / f64::from(target_rate),
            buffered: Vec::new(),
            cursor: 0.0,
        }
    }

    pub fn process(&mut self, stereo: Vec<f32>) -> Vec<f32> {
        if self.passthrough {
            return stereo;
        }
        self.buffered.extend_from_slice(&stereo);
        let frames = self.buffered.len() / 2;
        let produced = ((frames as f64 - 1.0 - self.cursor) / self.step)
            .ceil()
            .max(0.0) as usize;
        let mut output = Vec::with_capacity(produced * 2);
        for _ in 0..produced {
            output.extend_from_slice(&self.interpolate());
            self.cursor += self.step;
        }
        self.discard_consumed();
        output
    }

    fn interpolate(&self) -> [f32; 2] {
        let frames = self.buffered.len() / 2;
        let index = self.cursor as usize;
        let next = (index + 1).min(frames - 1);
        let fraction = (self.cursor - index as f64) as f32;
        [0, 1].map(|channel| {
            let left = self.buffered[index * 2 + channel];
            let right = self.buffered[next * 2 + channel];
            left + (right - left) * fraction
        })
    }

    fn discard_consumed(&mut self) {
        let frames = self.buffered.len() / 2;
        let consumed = (self.cursor as usize).min(frames);
        if consumed == 0 {
            return;
        }
        self.buffered.drain(..consumed * 2);
        self.cursor -= consumed as f64;
    }
}
