use super::SubtitleError;
use super::cue::{Collector, Reason};
use super::markup::caption_text;
use super::time::cue_span;

pub fn split_blocks(text: &str) -> Vec<Vec<&str>> {
    let mut blocks = Vec::new();
    let mut current = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                blocks.push(std::mem::take(&mut current));
            }
        } else {
            current.push(line);
        }
    }
    if !current.is_empty() {
        blocks.push(current);
    }
    blocks
}

pub fn timing_position(lines: &[&str]) -> Option<usize> {
    lines.iter().position(|line| line.contains("-->"))
}

pub fn timed_cue(
    index: usize,
    lines: &[&str],
    collector: &mut Collector,
) -> Result<(), SubtitleError> {
    let Some(timing) = timing_position(lines) else {
        collector.reject(index, Reason::MissingTiming);
        return Ok(());
    };
    match cue_span(lines[timing]) {
        Some((start, end)) => {
            let text = caption_text(&lines[timing + 1..]);
            collector.cue(index, start, end, text)
        }
        None => {
            collector.reject(index, Reason::BadTimestamp);
            Ok(())
        }
    }
}
