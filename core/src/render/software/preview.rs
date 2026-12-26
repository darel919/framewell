use super::argb::{argb_from_frame, frame_from_argb};
use super::decoded::Decoded;
use super::frame::render_frame_at;
use super::plan::{SourceNeed, needs, preview_size};
use crate::compositor::Frame;
use crate::model::{Project, Us};
use crate::render::output::active_sequence;

pub fn preview_needs(project: &Project, time_us: Us) -> Result<Vec<SourceNeed>, String> {
    needs(project, time_us, preview_size(active_sequence(project)?))
}

pub fn preview_frame(project: &Project, time_us: Us, pixels: &[i32]) -> Result<Vec<i32>, String> {
    let size = preview_size(active_sequence(project)?);
    let sources = preview_needs(project, time_us)?;
    let decoded = decode_sources(&sources, pixels)?;
    let frame = render_frame_at(project, time_us, size, &Decoded::new(decoded))?;
    Ok(argb_from_frame(&frame))
}

fn decode_sources(
    sources: &[SourceNeed],
    pixels: &[i32],
) -> Result<Vec<(String, Us, Frame)>, String> {
    let expected: usize = sources
        .iter()
        .map(|source| source.width * source.height)
        .sum();
    if pixels.len() != expected {
        return Err(format!(
            "expected {expected} source pixels for this frame but received {}",
            pixels.len()
        ));
    }
    let mut offset = 0;
    sources
        .iter()
        .map(|source| {
            let count = source.width * source.height;
            let slice = &pixels[offset..offset + count];
            offset += count;
            frame_from_argb(source.width, source.height, slice)
                .map(|frame| (source.media_id.clone(), source.source_us, frame))
                .ok_or_else(|| format!("source {} has no picture", source.media_id))
        })
        .collect()
}
