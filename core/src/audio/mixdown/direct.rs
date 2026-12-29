use super::BLOCK;
use crate::media::decode::stream::{Source, Stream};
use std::collections::VecDeque;

pub(super) struct Direct {
    stream: Stream<Box<dyn Source + Send>>,
    skip: usize,
    input: VecDeque<f32>,
    filled: i64,
    duration: i64,
}

impl Direct {
    pub(super) fn new(stream: Stream<Box<dyn Source + Send>>, skip: usize, duration: i64) -> Self {
        Self {
            stream,
            skip,
            input: VecDeque::new(),
            filled: 0,
            duration,
        }
    }

    pub(super) fn fill(&mut self, output: &mut [f32]) -> Result<(), String> {
        while self.input.len() < output.len() {
            let Some(chunk) = self.stream.next_chunk()? else {
                if self.filled == 0 && self.input.is_empty() {
                    return Err("The selected audio clip decoded no samples".into());
                }
                if self.duration - self.filled > BLOCK * 3 {
                    return Err("Audio ended before the selected clip".into());
                }
                break;
            };
            let drop = self.skip.min(chunk.len());
            self.skip -= drop;
            self.input.extend(&chunk[drop..]);
        }
        let count = self.input.len().min(output.len());
        for (target, value) in output.iter_mut().zip(self.input.drain(..count)) {
            *target = value;
        }
        self.filled += (output.len() / 2) as i64;
        Ok(())
    }
}
