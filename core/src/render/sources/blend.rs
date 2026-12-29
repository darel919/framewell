use super::Stream;
use crate::compositor::blend_pair;
use crate::model::Us;
use crate::render::software::plan::SourceNeed;
use crate::render::software::{argb_from_frame, frame_from_argb};
use crate::retime::TimedBlend;

pub fn argb(
    stream: &mut dyn Stream,
    need: &SourceNeed,
    blend: TimedBlend,
) -> Result<Vec<i32>, String> {
    let lower = picture(stream, need, blend.lower_us)?;
    let upper = picture(stream, need, blend.upper_us)?;
    let key = format!(
        "{}|{:?}|{}|{}|{}x{}",
        need.location,
        need.source_revision,
        blend.lower_us,
        blend.upper_us,
        need.width,
        need.height
    );
    let blended = blend_pair(&key, &lower, &upper, blend.weight)?;
    Ok(argb_from_frame(&blended))
}

fn picture(
    stream: &mut dyn Stream,
    need: &SourceNeed,
    time_us: Us,
) -> Result<crate::compositor::Frame, String> {
    let pixels = stream.argb(time_us, (need.width, need.height), need.reversed)?;
    frame_from_argb(need.width, need.height, &pixels)
        .ok_or_else(|| format!("source {} has no picture", need.media_id))
}
