use super::{Decoder, Picture};
use crate::compositor::Frame;

impl Decoder {
    pub fn reversed_picture(
        &mut self,
        time: i64,
        size: Option<(usize, usize)>,
    ) -> Result<Frame, String> {
        let picture = self.reverse_at(time)?;
        let frame = picture.layout.decode(&picture.bytes, size)?;
        Ok(self.tone_mapped_frame(frame))
    }

    fn reverse_at(&mut self, time: i64) -> Result<&Picture, String> {
        let target = time.max(0);
        if self.previous_for(target).is_none() {
            self.read_to_reverse_target(target)?;
        }
        self.previous_for(target)
            .or_else(|| self.queue.front())
            .ok_or_else(|| "The video decoder produced no picture".to_owned())
    }

    fn read_to_reverse_target(&mut self, target: i64) -> Result<(), String> {
        let passed = self
            .queue
            .front()
            .is_some_and(|picture| picture.time > target);
        if (self.consumed && passed) || self.far_ahead(target) {
            self.seek(target)?;
        }
        self.advance_to(target)?;
        if self.seek_us > 0
            && self
                .queue
                .front()
                .is_none_or(|picture| picture.time > target)
        {
            self.seek(0)?;
            self.advance_to(target)?;
        }
        Ok(())
    }
}
