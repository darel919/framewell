mod ass;
mod block;
mod cue;
mod decode;
mod error;
mod markup;
pub mod placement;
mod srt;
mod time;
mod ttml;
mod webvtt;
pub mod write;
mod xml;

use serde::Deserialize;

pub use cue::{Cue, Malformed, Parsed, Reason, Report};
pub use error::SubtitleError;

const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_CUES: usize = 50_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Format {
    Srt,
    WebVtt,
    AssSsa,
    Ttml,
}

pub fn parse(bytes: &[u8], format: Format) -> Result<Parsed, SubtitleError> {
    if bytes.len() > MAX_BYTES {
        return Err(SubtitleError::TooLarge { bytes: bytes.len() });
    }
    let text = decode::decode(bytes)?;
    let mut collector = cue::Collector::default();
    match format {
        Format::Srt => srt::parse(&text, &mut collector)?,
        Format::WebVtt => webvtt::parse(&text, &mut collector)?,
        Format::AssSsa => ass::parse(&text, &mut collector)?,
        Format::Ttml => ttml::parse(&text, &mut collector)?,
    }
    Ok(collector.finish())
}
