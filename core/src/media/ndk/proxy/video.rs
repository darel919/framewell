use super::{Host, Request, Span, Stop};
use crate::color::hdr::Hdr;
use crate::export::route::{SDR, Video};
use crate::media::ndk::encode::{Encoder, Settings};
use crate::media::ndk::extractor::Extractor;
use crate::media::ndk::format::{Key, MediaFormat};
use crate::media::ndk::video::Decoder;
use crate::media::proxy::plan;
use crate::media::source::track;
use crate::model::Renderer;

const MIME: &str = "video/avc";

pub fn encode(request: &Request, span: &Span, host: &dyn Host, path: &str) -> Result<bool, Stop> {
    let media = source_format(span.file, request.selected_video_track_index as usize)?;
    let mime = media.get_string(Key::Mime).unwrap_or_default();
    if !plan::native_video(&mime) {
        return Err(Stop::Fallback(format!("No native proxy path for {mime}")));
    }
    let hdr = source_hdr(&media);
    let mut decoder = Decoder::open(
        span.file,
        request.selected_video_track_index as usize,
        span.start_us,
        hdr.is_some(),
    )
    .map_err(Stop::Fallback)?
    .tone_mapped(hdr);
    let (width, height) = decoder.oriented_size()?;
    let size = plan::output_size(width, height, request.target_height);
    let (candidate, format) = request
        .encoders
        .iter()
        .find_map(|candidate| Some((candidate, plan::input_format(&candidate.formats)?)))
        .ok_or_else(|| {
            Stop::Fallback("No hardware H.264 encoder takes a YUV layout the engine fills".into())
        })?;
    let fps = plan::frame_rate(request.frame_rate);
    let video = Video {
        renderer: Renderer::Software,
        name: candidate.name.clone(),
        format,
        transfer: SDR,
        convert_sdr: false,
        zero_copy: false,
        fallback: None,
    };
    let settings = Settings {
        mime: MIME,
        bitrate: plan::bitrate(size.0, size.1, fps, candidate.bitrate_range),
        size,
        fps: fps as f32,
        high_profile: true,
        video: &video,
    };
    let (session, _) = Encoder::video(settings, path).map_err(Stop::Fallback)?;
    let mut encoder = session.anchored(0);
    if feed(&mut decoder, &mut encoder, span, host, size)? == 0 {
        return Ok(false);
    }
    encoder.finish(false, span.duration_us())?;
    Ok(true)
}

fn source_format(file: (i32, i64, i64), track_index: usize) -> Result<MediaFormat, Stop> {
    let extractor = Extractor::open(file.0, file.1, file.2).map_err(Stop::Fallback)?;
    extractor.select_video(track_index).map_err(Stop::Fallback)
}

fn source_hdr(format: &MediaFormat) -> Option<Hdr> {
    format
        .get_i32(Key::ColorTransfer)
        .and_then(|code| Hdr::of_transfer(track::transfer(code)))
}

fn feed(
    decoder: &mut Decoder,
    encoder: &mut Encoder,
    span: &Span,
    host: &dyn Host,
    size: (usize, usize),
) -> Result<usize, Stop> {
    let mut queued = 0;
    while let Some((time, frame)) = decoder.next_frame(Some(size), span.start_us)? {
        if time >= span.end_us {
            break;
        }
        let elapsed = time - span.start_us;
        encoder.picture(&frame, elapsed, false)?;
        queued += 1;
        if !host.progress(fraction(elapsed, span.duration_us()))? {
            return Err(Stop::Cancelled);
        }
    }
    Ok(queued)
}

fn fraction(elapsed: i64, duration: i64) -> f32 {
    (elapsed as f64 / duration.max(1) as f64).clamp(0.0, 1.0) as f32
}
