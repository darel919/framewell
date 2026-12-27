use super::extractor::Extractor;
use super::format::{Key, MediaFormat};
use crate::export::{matroska, mp4};
use crate::media::source::frame_rate::snap_frame_rate;
use crate::media::source::probe::{Colour, Probe, Timing, Track, interpret};
use crate::model::ColourSignal;
use std::path::PathBuf;

pub fn read_probe(fd: i32, offset: i64, length: i64) -> Result<Option<Probe>, String> {
    let extractor = Extractor::open(fd, offset, length)?;
    let mut tracks = (0..extractor.track_count())
        .map(|index| read_track(&extractor, index))
        .collect::<Result<Vec<Track>, String>>()?;
    let video = tracks
        .iter()
        .position(|track| track.mime.starts_with("video/"));
    if let Some(index) = video {
        tracks[index].colour.matrix = container_matrix(fd, offset, length, &tracks[index].mime);
        tracks[index].bitstream = container_signal(fd, offset, length, &tracks[index].mime);
    }
    let timing = match video {
        Some(index) => measure_timing(&extractor, index)?,
        None => Timing::default(),
    };
    Ok(interpret(&tracks, timing))
}

fn read_track(extractor: &Extractor, index: usize) -> Result<Track, String> {
    let format = extractor.track_format(index)?;
    Ok(Track {
        mime: format.get_string(Key::Mime).unwrap_or_default(),
        width: format.get_i32(Key::Width).unwrap_or(0),
        height: format.get_i32(Key::Height).unwrap_or(0),
        rotation: format.get_i32(Key::Rotation).unwrap_or(0),
        duration_us: format.get_i64(Key::DurationUs).unwrap_or(0),
        profile: format.get_i32(Key::Profile),
        colour: read_colour(&format),
        bitstream: None,
    })
}

fn read_colour(format: &MediaFormat) -> Colour {
    Colour {
        standard: format.get_i32(Key::ColorStandard),
        transfer: format.get_i32(Key::ColorTransfer),
        range: format.get_i32(Key::ColorRange),
        matrix: None,
    }
}

fn container_matrix(fd: i32, offset: i64, length: i64, mime: &str) -> Option<i32> {
    let start = u64::try_from(offset).ok()?;
    let length = u64::try_from(length).ok()?;
    let path = PathBuf::from(format!("/proc/self/fd/{fd}"));
    mp4::colour_matrix(&path, start, Some(length), mime).map(i32::from)
}

fn container_signal(fd: i32, offset: i64, length: i64, mime: &str) -> Option<ColourSignal> {
    let start = u64::try_from(offset).ok()?;
    let length = u64::try_from(length).ok();
    let path = PathBuf::from(format!("/proc/self/fd/{fd}"));
    let description = mp4::probe(&path, start, length, None, mime)
        .or_else(|| matroska::probe(&path, start, length, None, mime))?;
    let mut signals = description.headers.iter().map(|header| header.signal);
    let first = signals.next()?;
    signals.all(|signal| signal == first).then_some(first)
}

fn measure_timing(extractor: &Extractor, index: usize) -> Result<Timing, String> {
    extractor.select_track(index)?;
    let mut samples: i64 = 0;
    let mut first = i64::MAX;
    let mut last = i64::MIN;
    loop {
        let time = extractor.sample_time();
        if time < 0 {
            break;
        }
        samples += 1;
        first = first.min(time);
        last = last.max(time);
        if !extractor.advance() {
            break;
        }
    }
    Ok(Timing {
        frame_rate: snap_frame_rate(samples - 1, last.saturating_sub(first)),
        first_us: (samples > 0).then_some(first),
    })
}
