use super::extractor::Extractor;
use super::format::{Key, MediaFormat};
use crate::export::{matroska, mp4};
use crate::media::source::frame_rate::snap_frame_rate;
use crate::media::source::probe::{Colour, Probe, Timing, Track, interpret};
use crate::model::ColourSignal;
use std::path::PathBuf;

pub fn read_probe(
    fd: i32,
    offset: i64,
    length: i64,
    selected_video_track: Option<usize>,
) -> Result<Option<Probe>, String> {
    let extractor = Extractor::open(fd, offset, length)?;
    let mut tracks = (0..extractor.track_count())
        .map(|index| read_track(&extractor, index))
        .collect::<Result<Vec<Track>, String>>()?;
    let selected_video_track = selected_video_track.or_else(|| {
        tracks
            .iter()
            .position(|track| track.mime.starts_with("video/"))
    });
    if let Some(index) = selected_video_track
        && !tracks
            .get(index)
            .is_some_and(|track| track.mime.starts_with("video/"))
    {
        return Err("The selected source video track is no longer available".to_owned());
    }
    if let Some(index) = selected_video_track {
        let format = extractor.track_format(index)?;
        let track_id = format
            .integer(c"track-id")
            .and_then(|id| u32::try_from(id).ok());
        let video_count = tracks
            .iter()
            .filter(|track| track.mime.starts_with("video/"))
            .count();
        if track_id.is_some() || video_count == 1 {
            tracks[index].colour.matrix =
                container_matrix(fd, offset, length, track_id, &tracks[index].mime);
            tracks[index].bitstream =
                container_signal(fd, offset, length, track_id, &tracks[index].mime);
        }
    }
    let timing = match selected_video_track {
        Some(index) => measure_timing(&extractor, index)?,
        None => Timing::default(),
    };
    Ok(interpret(&tracks, timing, selected_video_track))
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

fn container_matrix(
    fd: i32,
    offset: i64,
    length: i64,
    track_id: Option<u32>,
    mime: &str,
) -> Option<i32> {
    let start = u64::try_from(offset).ok()?;
    let length = u64::try_from(length).ok()?;
    let path = PathBuf::from(format!("/proc/self/fd/{fd}"));
    let description = mp4::probe(&path, start, Some(length), track_id, mime)
        .or_else(|| matroska::probe(&path, start, Some(length), track_id, mime))?;
    description
        .container_colour
        .iter()
        .filter_map(|signal| signal.matrix)
        .chain(
            description
                .headers
                .iter()
                .filter_map(|header| header.signal.matrix),
        )
        .next()
        .map(i32::from)
}

fn container_signal(
    fd: i32,
    offset: i64,
    length: i64,
    track_id: Option<u32>,
    mime: &str,
) -> Option<ColourSignal> {
    let start = u64::try_from(offset).ok()?;
    let length = u64::try_from(length).ok();
    let path = PathBuf::from(format!("/proc/self/fd/{fd}"));
    let description = mp4::probe(&path, start, length, track_id, mime)
        .or_else(|| matroska::probe(&path, start, length, track_id, mime))?;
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
