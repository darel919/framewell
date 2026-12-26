use super::codec::{Codec, Output};
use super::extractor::Extractor;
use super::ffi::BUFFER_FLAG_END_OF_STREAM;
use super::format::{Key, MediaFormat};
use crate::media::decode::format::{Layout, PCM_16BIT, PCM_FLOAT};
use crate::media::decode::stream::{Event, Source};

const TIMEOUT_US: i64 = 10_000;
const AUDIO_PREFIX: &str = "audio/";

pub struct PcmSource {
    extractor: Extractor,
    codec: Option<Codec>,
    origin_us: i64,
    input_done: bool,
    output_done: bool,
}

impl PcmSource {
    pub fn open(fd: i32, offset: i64, length: i64, start_us: i64) -> Result<Self, String> {
        let extractor = Extractor::open(fd, offset, length)?;
        let Some(track) = audio_track(&extractor)? else {
            return Ok(Self::silent(extractor));
        };
        extractor.select_track(track)?;
        if start_us > 0 {
            extractor.seek_previous_sync(start_us)?;
        }
        let origin_us = extractor.sample_time().max(0);
        let mut format = extractor.track_format(track)?;
        let mime = format
            .get_string(Key::Mime)
            .ok_or("The audio track has no MIME type")?;
        let codec = start_decoder(&mut format, &mime)?;
        Ok(Self {
            extractor,
            codec: Some(codec),
            origin_us,
            input_done: false,
            output_done: false,
        })
    }

    fn silent(extractor: Extractor) -> Self {
        Self {
            extractor,
            codec: None,
            origin_us: 0,
            input_done: true,
            output_done: true,
        }
    }
}

impl Source for PcmSource {
    fn origin_us(&self) -> i64 {
        self.origin_us
    }

    fn next_event(&mut self) -> Result<Event, String> {
        let mut pending = 0;
        while !self.output_done {
            let Some(codec) = self.codec.as_ref() else {
                break;
            };
            if !self.input_done {
                feed(codec, &self.extractor, &mut self.input_done, TIMEOUT_US)?;
            }
            pending += 1;
            if pending > 500 {
                return Err("Audio decoder stalled".into());
            }
            if let Some(event) = drain(codec, &mut self.output_done)? {
                return Ok(event);
            }
        }
        Ok(Event::End)
    }
}

fn start_decoder(format: &mut MediaFormat, mime: &str) -> Result<Codec, String> {
    let mut codec = Codec::decoder(mime)?;
    format.set_i32(Key::PcmEncoding, PCM_FLOAT);
    codec.configure(format)?;
    codec.start()?;
    Ok(codec)
}

fn audio_track(extractor: &Extractor) -> Result<Option<usize>, String> {
    for index in 0..extractor.track_count() {
        let format = extractor.track_format(index)?;
        if format
            .get_string(Key::Mime)
            .is_some_and(|mime| mime.starts_with(AUDIO_PREFIX))
        {
            return Ok(Some(index));
        }
    }
    Ok(None)
}

pub(super) fn feed(
    codec: &Codec,
    extractor: &Extractor,
    input_done: &mut bool,
    timeout_us: i64,
) -> Result<(), String> {
    let Some(index) = codec.dequeue_input(timeout_us) else {
        return Ok(());
    };
    let time_us = extractor.sample_time();
    if time_us < 0 {
        codec.queue_input(index, 0, 0, BUFFER_FLAG_END_OF_STREAM)?;
        *input_done = true;
        return Ok(());
    }
    let size = codec.with_input(index, |buffer| extractor.read_sample(buffer))?;
    if size < 0 {
        return Err(format!("Cannot read compressed sample at {time_us} us"));
    }
    codec.queue_input(index, size as usize, time_us as u64, 0)?;
    extractor.advance();
    Ok(())
}

fn drain(codec: &Codec, output_done: &mut bool) -> Result<Option<Event>, String> {
    match codec.dequeue_output(TIMEOUT_US) {
        Output::Pending => Ok(None),
        Output::FormatChanged => {
            let layout = layout_of(&codec.output_format()?)?;
            Ok(Some(Event::Format(layout)))
        }
        Output::Buffer { index, info } => {
            let end = info.flags & BUFFER_FLAG_END_OF_STREAM != 0;
            let frames = (info.size > 0)
                .then(|| codec.with_output(index, info.offset, info.size, <[u8]>::to_vec))
                .transpose()?;
            codec.release_output(index)?;
            *output_done = end;
            Ok(match frames {
                Some(bytes) => Some(Event::Frames(bytes)),
                None if end => Some(Event::End),
                None => None,
            })
        }
    }
}

fn layout_of(format: &MediaFormat) -> Result<Layout, String> {
    let channels = format
        .get_i32(Key::ChannelCount)
        .ok_or("The decoder's output has no channel count")?;
    let rate = format
        .get_i32(Key::SampleRate)
        .ok_or("The decoder's output has no sample rate")?;
    Ok(Layout {
        channels: usize::try_from(channels)
            .map_err(|_| format!("Invalid channel count {channels}"))?,
        rate: u32::try_from(rate).map_err(|_| format!("Invalid sample rate {rate}"))?,
        encoding: format.get_i32(Key::PcmEncoding).unwrap_or(PCM_16BIT),
    })
}
