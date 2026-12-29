mod boxes;
pub(super) mod config;
#[cfg(any(target_os = "android", test))]
pub(crate) mod content_light;
mod fragments;
#[cfg(test)]
mod light_tests;
mod samples;
#[cfg(test)]
mod tests;
mod track;
pub(super) mod window;

use super::bitstream::{Header, Signal};
use super::light::ContentLight;
use boxes::walk;
use fragments::Fragment;
use serde::{Deserialize, Serialize};
use std::ops::Range;
use std::path::Path;
use track::{TrackEntry, read_tracks, video_track};
use window::Window;

const PROBE_SAMPLES: u32 = 4;
const MAX_TOP_LEVEL_BOXES: usize = 65_536;
const MAX_RETAINED_RANGES: usize = 16_384;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Inspection {
    pub container: String,
    pub tracks: Vec<SampleDescription>,
    pub samples: u32,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SampleDescription {
    pub mime: String,
    pub container_colour: Vec<Signal>,
    #[serde(default)]
    pub icc: bool,
    pub headers: Vec<Header>,
    pub hdr_metadata: bool,
    #[serde(default)]
    pub display_rotation: Option<u16>,
    #[serde(default)]
    pub content_light: Option<ContentLight>,
}

#[derive(Default)]
struct Layout {
    file_type: bool,
    fragments: Vec<Fragment>,
    media_data: Vec<Range<u64>>,
    movie: Option<Range<u64>>,
}

pub fn inspect(path: &Path) -> Option<Inspection> {
    let mut window = Window::open(path, 0, None)?;
    let layout = layout(&mut window)?;
    let movie = layout.movie?;
    let mut videos = read_tracks(&mut window, movie.clone())?
        .into_iter()
        .filter(|track| track.video);
    let video = videos.next()?;
    if videos.next().is_some() {
        return None;
    }
    let rotation = video.display_rotation;
    let parsed_video = video_track(&mut window, video.media_info?)?;
    let mut inspection = if layout.fragments.is_empty() {
        parsed_video.inspect(&mut window, &layout.media_data)?
    } else {
        let defaults = fragments::read_defaults(&mut window, movie)?;
        parsed_video.inspect_fragments(
            &mut window,
            &layout.fragments,
            &layout.media_data,
            video.id?,
            &defaults,
        )?
    };
    for track in &mut inspection.tracks {
        track.display_rotation = rotation;
    }
    Some(inspection)
}

pub fn probe(
    path: &Path,
    start: u64,
    length: Option<u64>,
    track_id: Option<u32>,
    mime: &str,
) -> Option<SampleDescription> {
    let mut window = Window::open(path, start, length)?;
    let layout = layout(&mut window)?;
    let movie = layout.movie?;
    let tracks = read_tracks(&mut window, movie.clone())?;
    let selected = select_track(tracks, track_id)?;
    let rotation = selected.display_rotation;
    let video = video_track(&mut window, selected.media_info?)?;
    let sample = if layout.fragments.is_empty() {
        video.probe(&mut window, &layout.media_data, mime, PROBE_SAMPLES)
    } else {
        let defaults = fragments::read_defaults(&mut window, movie)?;
        video.probe_fragments(
            &mut window,
            fragments::FragmentScan {
                fragments: &layout.fragments,
                media_data: &layout.media_data,
                track_id: selected.id?,
                defaults: &defaults,
                limit: Some(PROBE_SAMPLES),
            },
            mime,
        )
    }?;
    Some(SampleDescription {
        display_rotation: rotation,
        ..sample
    })
}

#[cfg(any(target_os = "android", test))]
pub fn colour_matrix(path: &Path, start: u64, length: Option<u64>, mime: &str) -> Option<u16> {
    let description = probe(path, start, length, None, mime)?;
    let mut matrices = description
        .container_colour
        .iter()
        .filter_map(|signal| signal.matrix)
        .chain(
            description
                .headers
                .iter()
                .filter_map(|header| header.signal.matrix),
        );
    let matrix = matrices.next()?;
    matrices
        .all(|observed| observed == matrix)
        .then_some(matrix)
}

fn select_track(tracks: Vec<TrackEntry>, track_id: Option<u32>) -> Option<TrackEntry> {
    let mut videos = tracks.into_iter().filter(|track| track.video);
    match track_id {
        Some(id) => videos.find(|track| track.id == Some(id)),
        None => {
            let only = videos.next()?;
            videos.next().is_none().then_some(only)
        }
    }
}

fn layout(window: &mut Window) -> Option<Layout> {
    let mut layout = Layout::default();
    let mut scanned = 0;
    let length = window.length();
    walk(window, 0..length, |_, atom| {
        if scanned == MAX_TOP_LEVEL_BOXES {
            return None;
        }
        scanned += 1;
        match &atom.kind {
            b"ftyp" => layout.file_type = true,
            b"mdat" => {
                if layout.media_data.len() == MAX_RETAINED_RANGES {
                    return None;
                }
                layout.media_data.push(atom.payload);
            }
            b"moof" => {
                if layout.fragments.len() == MAX_RETAINED_RANGES {
                    return None;
                }
                layout.fragments.push(Fragment {
                    start: atom.start,
                    payload: atom.payload,
                });
            }
            b"moov" if layout.movie.is_some() => return None,
            b"moov" => layout.movie = Some(atom.payload),
            _ => {}
        }
        Some(())
    })?;
    layout.file_type.then_some(layout)
}
