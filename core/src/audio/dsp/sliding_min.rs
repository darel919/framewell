use std::collections::VecDeque;

pub struct SlidingMin {
    span: u64,
    pushed: u64,
    candidates: VecDeque<(u64, f64)>,
}

impl SlidingMin {
    pub fn new(window: usize) -> Self {
        let span = window.max(1);
        Self {
            span: span as u64,
            pushed: 0,
            candidates: VecDeque::with_capacity(span),
        }
    }

    pub fn push(&mut self, value: f64) -> f64 {
        let index = self.pushed;
        self.pushed += 1;
        while self
            .candidates
            .back()
            .is_some_and(|&(_, kept)| kept >= value)
        {
            self.candidates.pop_back();
        }
        self.candidates.push_back((index, value));
        while self
            .candidates
            .front()
            .is_some_and(|&(oldest, _)| oldest + self.span <= index)
        {
            self.candidates.pop_front();
        }
        self.candidates.front().map_or(value, |&(_, min)| min)
    }
}
