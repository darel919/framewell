mod ebml;
#[cfg(test)]
mod tests;
mod tracks;

use super::bitstream::{Codec, Observations, Signal};
use super::mp4::window::Window;
use super::mp4::{SampleDescription, config};
use ebml::{Header, header};
use std::path::Path;
use tracks::{Colour, TRACK_TYPE_VIDEO, Track, parse_tracks};

const EBML_HEADER: u32 = 0x1A45_DFA3;
const SEGMENT: u32 = 0x1853_8067;
const TRACKS: u32 = 0x1654_AE6B;
const UNSPECIFIED: u16 = 2;
const MAX_TOP_LEVEL_ELEMENTS: usize = 4_096;
const MAX_TRACKS_BYTES: u64 = 1024 * 1024;
const MAX_HEADER_BYTES: u64 = 12;

pub fn probe(
    path: &Path,
    start: u64,
    length: Option<u64>,
    track_id: Option<u32>,
    mime: &str,
) -> Option<SampleDescription> {
    let mut window = Window::open(path, start, length)?;
    let tracks = parse_tracks(&tracks_body(&mut window)?)?;
    describe(select(tracks, track_id, mime)?)
}

fn select(tracks: Vec<Track>, track_id: Option<u32>, mime: &str) -> Option<Track> {
    let mut candidates: Vec<Track> = tracks
        .into_iter()
        .filter(|track| {
            track.kind == TRACK_TYPE_VIDEO
                && codec_of(&track.codec_id).is_some_and(|(codec_mime, _)| codec_mime == mime)
        })
        .collect();
    if let Some(id) = track_id
        && let Some(index) = candidates
            .iter()
            .position(|track| track.number == u64::from(id))
    {
        return Some(candidates.swap_remove(index));
    }
    if candidates.len() == 1 {
        candidates.pop()
    } else {
        None
    }
}

fn describe(track: Track) -> Option<SampleDescription> {
    let (mime, codec) = codec_of(&track.codec_id)?;
    let mut observations = Observations::default();
    if let Some(codec) = codec {
        config::parse(codec, &track.codec_private, &mut observations);
    }
    Some(SampleDescription {
        mime: mime.to_owned(),
        container_colour: container_colour(track.colour.as_ref()),
        icc: false,
        headers: observations.headers,
        hdr_metadata: track
            .colour
            .as_ref()
            .is_some_and(|colour| colour.static_metadata),
        display_rotation: track.display_rotation,
        content_light: None,
    })
}

fn codec_of(codec_id: &str) -> Option<(&'static str, Option<Codec>)> {
    Some(match codec_id {
        "V_MPEG4/ISO/AVC" => (Codec::Avc.mime(), Some(Codec::Avc)),
        "V_MPEGH/ISO/HEVC" => (Codec::Hevc.mime(), Some(Codec::Hevc)),
        "V_AV1" => (Codec::Av1.mime(), Some(Codec::Av1)),
        "V_VP9" => ("video/x-vnd.on2.vp9", None),
        "V_VP8" => ("video/x-vnd.on2.vp8", None),
        _ => return None,
    })
}

fn container_colour(colour: Option<&Colour>) -> Vec<Signal> {
    colour.map_or_else(Vec::new, |colour| {
        vec![Signal {
            primaries: Some(code(colour.primaries)),
            transfer: Some(code(colour.transfer)),
            matrix: Some(code(colour.matrix)),
            full_range: match colour.range {
                Some(1) => Some(false),
                Some(2) => Some(true),
                _ => None,
            },
        }]
    })
}

fn code(value: Option<u64>) -> u16 {
    value.map_or(UNSPECIFIED, |value| {
        u16::try_from(value).unwrap_or(u16::MAX)
    })
}

fn tracks_body(window: &mut Window) -> Option<Vec<u8>> {
    let ebml = read_header(window, 0)?;
    if ebml.id != EBML_HEADER {
        return None;
    }
    let segment_at = body_end(0, ebml)?;
    let segment = read_header(window, segment_at)?;
    if segment.id != SEGMENT {
        return None;
    }
    let start = segment_at.checked_add(header_len(segment))?;
    let end = match segment.size {
        Some(size) => start.checked_add(size)?.min(window.length()),
        None => window.length(),
    };
    find_tracks(window, start, end)
}

fn find_tracks(window: &mut Window, mut at: u64, end: u64) -> Option<Vec<u8>> {
    for _ in 0..MAX_TOP_LEVEL_ELEMENTS {
        if at >= end {
            return None;
        }
        let element = read_header(window, at)?;
        let body = at.checked_add(header_len(element))?;
        let size = element.size?;
        if element.id == TRACKS {
            if size > MAX_TRACKS_BYTES {
                return None;
            }
            return window.read(body..body.checked_add(size)?);
        }
        at = body.checked_add(size)?;
    }
    None
}

fn read_header(window: &mut Window, at: u64) -> Option<Header> {
    let end = at.checked_add(MAX_HEADER_BYTES)?.min(window.length());
    header(&window.read(at..end)?)
}

fn body_end(at: u64, element: Header) -> Option<u64> {
    at.checked_add(header_len(element))?
        .checked_add(element.size?)
}

fn header_len(element: Header) -> u64 {
    u64::try_from(element.len).unwrap_or(u64::MAX)
}
