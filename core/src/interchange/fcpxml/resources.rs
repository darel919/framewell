use crate::model::{Media, MediaKind, Project, Rate, Sequence};

use super::super::xml::escape;
use super::time::seconds;
use super::{FORMAT_ID, asset_id, push_line};

pub fn push(out: &mut String, project: &Project, sequence: &Sequence) {
    push_line(out, 2, "<resources>");
    push_format(out, sequence);
    for (index, media) in project.media.iter().enumerate() {
        push_asset(out, index, media);
    }
    push_line(out, 2, "</resources>");
}

fn push_format(out: &mut String, sequence: &Sequence) {
    let (num, den) = Rate::of(sequence).parts();
    let (width, height) = (sequence.width, sequence.height);
    let line = format!(
        "<format id=\"{FORMAT_ID}\" name=\"FFVideoFormat{width}x{height}\" frameDuration=\"{den}/{num}s\" width=\"{width}\" height=\"{height}\"/>"
    );
    push_line(out, 4, &line);
}

fn push_asset(out: &mut String, index: usize, media: &Media) {
    let has_video = media.kind != MediaKind::Audio;
    let has_audio = media.has_audio || media.kind == MediaKind::Audio;
    let format_attribute = if has_video {
        format!(" format=\"{FORMAT_ID}\"")
    } else {
        String::new()
    };
    let line = format!(
        "<asset id=\"{}\" name=\"{}\" src=\"{}\" start=\"0s\" duration=\"{}\" hasVideo=\"{}\" hasAudio=\"{}\"{format_attribute}/>",
        asset_id(index),
        escape(&media.name),
        escape(&media.uri),
        seconds(media.duration_us),
        u8::from(has_video),
        u8::from(has_audio),
    );
    push_line(out, 4, &line);
}
