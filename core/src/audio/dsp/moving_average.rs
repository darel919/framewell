pub struct MovingAverage {
    values: Vec<f64>,
    head: usize,
    sum: f64,
}

impl MovingAverage {
    pub fn filled(window: usize, value: f64) -> Self {
        let window = window.max(1);
        Self {
            values: vec![value; window],
            head: 0,
            sum: value * window as f64,
        }
    }

    pub fn push(&mut self, value: f64) -> f64 {
        let oldest = std::mem::replace(&mut self.values[self.head], value);
        self.head = (self.head + 1) % self.values.len();
        self.sum += value - oldest;
        self.sum / self.values.len() as f64
    }
}
