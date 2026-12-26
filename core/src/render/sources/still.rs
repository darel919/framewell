use super::Stream;
use crate::model::Us;
use crate::trace;

pub struct Still {
    media_id: String,
    pixels: Vec<i32>,
}

impl Still {
    pub fn new(media_id: &str, pixels: Vec<i32>) -> Self {
        trace::cpu_copy("still-decode", media_id, pixels.len() * 4);
        Self {
            media_id: media_id.to_owned(),
            pixels,
        }
    }
}

impl Stream for Still {
    fn argb(&mut self, _time_us: Us, _size: (usize, usize)) -> Result<Vec<i32>, String> {
        trace::cpu_copy("still-reuse", &self.media_id, self.pixels.len() * 4);
        Ok(self.pixels.clone())
    }
}
