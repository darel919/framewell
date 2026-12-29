use super::vui::reconcile;
use crate::model::{ColourSignal, Rate};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Video,
    Audio,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Colour {
    pub standard: Option<i32>,
    pub transfer: Option<i32>,
    pub range: Option<i32>,
    pub matrix: Option<i32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Track {
    pub mime: String,
    pub width: i32,
    pub height: i32,
    pub rotation: i32,
    pub duration_us: i64,
    pub profile: Option<i32>,
    pub colour: Colour,
    pub bitstream: Option<ColourSignal>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Timing {
    pub frame_rate: Option<Rate>,
    pub first_us: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoFacts {
    pub mime: String,
    pub profile: Option<i32>,
    pub colour: Colour,
    pub colour_conflict: bool,
    pub bitstream_complete: bool,
    pub rotation: i32,
    pub first_us: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Probe {
    pub kind: Kind,
    pub duration_us: i64,
    pub width: i32,
    pub height: i32,
    pub has_audio: bool,
    pub audio_mime: Option<String>,
    pub frame_rate: Option<Rate>,
    pub selected_video_track_index: Option<u32>,
    pub video: Option<VideoFacts>,
}

pub fn interpret(
    tracks: &[Track],
    timing: Timing,
    selected_video_track: Option<usize>,
) -> Option<Probe> {
    let video = selected_video_track
        .and_then(|index| tracks.get(index))
        .filter(|track| track.mime.starts_with("video/"));
    let audio = tracks.iter().find(|track| track.mime.starts_with("audio/"));
    let has_audio = audio.is_some();
    if video.is_none() && !has_audio {
        return None;
    }
    let (width, height) = video.map_or((0, 0), oriented_size);
    Some(Probe {
        kind: if video.is_some() {
            Kind::Video
        } else {
            Kind::Audio
        },
        duration_us: tracks
            .iter()
            .map(|track| track.duration_us)
            .max()
            .unwrap_or(0),
        width,
        height,
        has_audio,
        audio_mime: audio.map(|track| track.mime.clone()),
        frame_rate: video.and(timing.frame_rate),
        selected_video_track_index: selected_video_track
            .and_then(|index| u32::try_from(index).ok()),
        video: video.map(|track| video_facts(track, timing.first_us)),
    })
}

fn oriented_size(track: &Track) -> (i32, i32) {
    if matches!(track.rotation, 90 | 270) {
        (track.height, track.width)
    } else {
        (track.width, track.height)
    }
}

fn video_facts(track: &Track, first_us: Option<i64>) -> VideoFacts {
    let reconciled = reconcile(track.colour, track.bitstream.as_ref());
    VideoFacts {
        mime: track.mime.clone(),
        profile: track.profile,
        colour: reconciled.colour,
        colour_conflict: reconciled.conflict,
        bitstream_complete: reconciled.complete,
        rotation: track.rotation,
        first_us,
    }
}
