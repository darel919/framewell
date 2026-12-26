use super::request::Request;
use super::sink::{Flow, Sink};
use super::stream::{Source, Stream};
use crate::media::ndk;

pub struct Job {
    stream: Stream<Box<dyn Source + Send>>,
    sink: Box<dyn Sink>,
    finished: bool,
}

impl Job {
    pub fn open(fd: i32, offset: i64, length: i64, request: &Request) -> Result<Self, String> {
        let source = ndk::open_pcm(fd, offset, length, request.start_us())?;
        let stream = Stream::new(source, request.rate_hz());
        let sink = request.sink(stream.origin_us());
        Ok(Self {
            stream,
            sink,
            finished: false,
        })
    }

    pub fn origin_us(&self) -> i64 {
        self.stream.origin_us()
    }

    pub fn step(&mut self) -> Result<bool, String> {
        if self.finished {
            return Ok(true);
        }
        match self.stream.next_chunk()? {
            None => self.finished = true,
            Some(chunk) => {
                if !chunk.is_empty() && self.sink.accept(&chunk) == Flow::Done {
                    self.finished = true;
                }
            }
        }
        Ok(self.finished)
    }

    pub fn take(&mut self) -> Vec<f32> {
        self.sink.take()
    }

    pub fn finish(&mut self) -> Vec<f32> {
        self.sink.finish()
    }
}
