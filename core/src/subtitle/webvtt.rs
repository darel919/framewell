use super::block::{split_blocks, timed_cue, timing_position};
use super::cue::{Collector, Reason};
use super::{Format, SubtitleError};

pub fn parse(text: &str, collector: &mut Collector) -> Result<(), SubtitleError> {
    let mut blocks = split_blocks(text).into_iter();
    let header_is_valid = blocks
        .next()
        .and_then(|header| header.first().copied())
        .is_some_and(is_header);
    if !header_is_valid {
        return Err(SubtitleError::InvalidDocument {
            format: Format::WebVtt,
            reason: "missing WEBVTT header",
        });
    }
    for (position, block) in blocks.enumerate() {
        cue_block(position + 1, &block, collector)?;
    }
    Ok(())
}

fn is_header(line: &str) -> bool {
    line.strip_prefix("WEBVTT")
        .is_some_and(|rest| rest.is_empty() || rest.starts_with([' ', '\t']))
}

fn cue_block(index: usize, lines: &[&str], collector: &mut Collector) -> Result<(), SubtitleError> {
    if let Some(timing) = timing_position(lines) {
        record_settings(lines[timing], collector);
        return timed_cue(index, lines, collector);
    }
    match lines
        .first()
        .and_then(|line| line.split_whitespace().next())
    {
        Some("NOTE") => {}
        Some("STYLE") => collector.unsupported("WebVTT STYLE block"),
        Some("REGION") => collector.unsupported("WebVTT REGION block"),
        _ => collector.reject(index, Reason::MissingTiming),
    }
    Ok(())
}

fn record_settings(timing: &str, collector: &mut Collector) {
    for setting in timing.split_whitespace().skip(3) {
        let name = setting.split(':').next().unwrap_or_default();
        collector.unsupported(format!("WebVTT cue setting {name}"));
    }
}
