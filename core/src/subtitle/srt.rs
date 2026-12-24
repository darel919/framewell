use super::SubtitleError;
use super::block::{split_blocks, timed_cue};
use super::cue::Collector;

pub fn parse(text: &str, collector: &mut Collector) -> Result<(), SubtitleError> {
    for (position, block) in split_blocks(text).iter().enumerate() {
        timed_cue(position + 1, block, collector)?;
    }
    Ok(())
}
