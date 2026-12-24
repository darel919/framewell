pub struct DelayLine {
    buf: Vec<f32>,
    head: usize,
}

impl DelayLine {
    pub fn new(max_delay: usize) -> Self {
        Self {
            buf: vec![0.0; max_delay.max(1) + 2],
            head: 0,
        }
    }

    pub fn read(&self, delay: f64) -> f64 {
        let len = self.buf.len();
        let delay = delay.clamp(1.0, (len - 2) as f64);
        let position = self.head as f64 + len as f64 - delay;
        let whole = position.floor();
        let fraction = position - whole;
        let first = whole as usize % len;
        let second = (first + 1) % len;
        let a = f64::from(self.buf[first]);
        let b = f64::from(self.buf[second]);
        a + (b - a) * fraction
    }

    pub fn write(&mut self, sample: f64) {
        self.buf[self.head] = sample as f32;
        self.head = (self.head + 1) % self.buf.len();
    }
}
