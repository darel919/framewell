use super::Cue;
use serde::Deserialize;

const WEBVTT_HEADER: &str = "WEBVTT\n\n";
const MILLIS_PER_SECOND: i64 = 1_000;
const MILLIS_PER_MINUTE: i64 = 60 * MILLIS_PER_SECOND;
const MILLIS_PER_HOUR: i64 = 60 * MILLIS_PER_MINUTE;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SidecarFormat {
    Srt,
    WebVtt,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SidecarRequest {
    pub format: SidecarFormat,
    pub cues: Vec<Cue>,
}

pub fn sidecar(format: SidecarFormat, cues: &[Cue]) -> String {
    let mut out = String::new();
    if format == SidecarFormat::WebVtt {
        out.push_str(WEBVTT_HEADER);
    }
    let captions = cues
        .iter()
        .map(|cue| (cue, caption_lines(&cue.text)))
        .filter(|(_, lines)| !lines.is_empty());
    for (number, (cue, lines)) in captions.enumerate() {
        push_block(&mut out, format, number + 1, cue, &lines);
    }
    out
}

fn caption_lines(text: &str) -> Vec<&str> {
    text.split(['\n', '\r'])
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect()
}

fn push_block(out: &mut String, format: SidecarFormat, number: usize, cue: &Cue, lines: &[&str]) {
    if format == SidecarFormat::Srt {
        out.push_str(&format!("{number}\n"));
    }
    out.push_str(&timing_line(format, cue));
    out.push('\n');
    for line in lines {
        out.push_str(&escape(format, line));
        out.push('\n');
    }
    out.push('\n');
}

fn timing_line(format: SidecarFormat, cue: &Cue) -> String {
    let separator = match format {
        SidecarFormat::Srt => ',',
        SidecarFormat::WebVtt => '.',
    };
    format!(
        "{} --> {}",
        stamp(cue.start_us, separator),
        stamp(cue.end_us, separator)
    )
}

fn stamp(us: i64, separator: char) -> String {
    let millis = us.max(0).saturating_add(500) / 1_000;
    let hours = millis / MILLIS_PER_HOUR;
    let minutes = millis % MILLIS_PER_HOUR / MILLIS_PER_MINUTE;
    let seconds = millis % MILLIS_PER_MINUTE / MILLIS_PER_SECOND;
    let fraction = millis % MILLIS_PER_SECOND;
    format!("{hours:02}:{minutes:02}:{seconds:02}{separator}{fraction:03}")
}

fn escape(format: SidecarFormat, line: &str) -> String {
    match format {
        SidecarFormat::Srt => line.to_owned(),
        SidecarFormat::WebVtt => line
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;"),
    }
}
