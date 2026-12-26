use super::{Host, Span, Stop};
use crate::audio::mixdown::{BLOCK, RATE, frame, time};
use crate::media::decode::stream::Stream;
use crate::media::ndk::encode::Encoder;
use crate::media::ndk::extractor::Extractor;
use crate::media::ndk::format::{Key, MediaFormat};
use crate::media::ndk::mux::Mux;
use crate::media::ndk::open_pcm;

const AAC: &str = "audio/mp4a-latm";
const AUDIO: &str = "audio/";
const CHANNELS: usize = 2;

pub fn encode(span: &Span, host: &dyn Host, path: &str) -> Result<bool, Stop> {
    let extractor =
        Extractor::open(span.file.0, span.file.1, span.file.2).map_err(Stop::Fallback)?;
    let Some(format) = select_audio(&extractor)? else {
        return Ok(false);
    };
    if format.get_string(Key::Mime).as_deref() == Some(AAC) {
        copy(&extractor, &format, span, host, path)
    } else {
        transcode(span, host, path)
    }
}

fn select_audio(extractor: &Extractor) -> Result<Option<MediaFormat>, String> {
    for index in 0..extractor.track_count() {
        let format = extractor.track_format(index)?;
        if format
            .get_string(Key::Mime)
            .is_some_and(|mime| mime.starts_with(AUDIO))
        {
            extractor.select_track(index)?;
            return Ok(Some(format));
        }
    }
    Ok(None)
}

fn copy(
    extractor: &Extractor,
    format: &MediaFormat,
    span: &Span,
    host: &dyn Host,
    path: &str,
) -> Result<bool, Stop> {
    if span.start_us > 0 {
        extractor.seek_previous_sync(span.start_us)?;
    }
    let mut mux = Mux::create(path)?;
    let track = mux.track(format)?;
    mux.start()?;
    let mut buffer = Vec::new();
    let mut written = 0;
    loop {
        let sample = extractor.sample_time();
        if sample < 0 || sample >= span.end_us {
            break;
        }
        if sample >= span.start_us {
            write_sample(extractor, &mux, track, sample - span.start_us, &mut buffer)?;
            written += 1;
            if !host.progress(0.0)? {
                return Err(Stop::Cancelled);
            }
        }
        if !extractor.advance() {
            break;
        }
    }
    if written == 0 {
        return Ok(false);
    }
    mux.finish()?;
    Ok(true)
}

fn write_sample(
    extractor: &Extractor,
    mux: &Mux,
    track: usize,
    pts: i64,
    buffer: &mut Vec<u8>,
) -> Result<(), String> {
    let size = extractor.sample_size()?;
    buffer.resize(size, 0);
    if extractor.read_sample(buffer.as_mut_slice()) != size as isize {
        return Err(format!("Cannot read compressed audio at {pts} us"));
    }
    mux.write(track, buffer.as_slice(), pts, extractor.sample_flags())
}

fn transcode(span: &Span, host: &dyn Host, path: &str) -> Result<bool, Stop> {
    let source =
        open_pcm(span.file.0, span.file.1, span.file.2, span.start_us).map_err(Stop::Fallback)?;
    let mut stream = Stream::new(source, RATE as u32);
    let origin = stream.origin_us();
    let first = frame(span.start_us - origin).max(0);
    let last = frame(span.end_us - origin).max(first);
    let mut encoder = Encoder::audio(RATE as i32, path)
        .map_err(Stop::Fallback)?
        .anchored(0);
    let mut position = 0;
    let mut blocks = 0;
    while let Some(chunk) = stream.next_chunk()? {
        let frames = (chunk.len() / CHANNELS) as i64;
        let to = (position + frames).min(last);
        for start in (position.max(first)..to).step_by(BLOCK as usize) {
            let end = (start + BLOCK).min(to);
            let from = (start - position) as usize * CHANNELS;
            let until = (end - position) as usize * CHANNELS;
            encoder.samples(
                &chunk[from..until],
                (origin + time(start) - span.start_us).max(0),
            )?;
            blocks += 1;
            if !host.progress(0.0)? {
                return Err(Stop::Cancelled);
            }
        }
        position += frames;
        if position >= last {
            break;
        }
    }
    if blocks == 0 {
        return Ok(false);
    }
    encoder.finish(false, (origin + time(last) - span.start_us).max(0))?;
    Ok(true)
}
