use std::collections::HashMap;

use crate::model::{Clip, Media, Project, Rate, Sequence, Track};
use crate::retime::{is_keyed, source_span};

#[derive(Debug, Clone, Copy)]
pub struct Source<'a> {
    pub index: usize,
    pub media: &'a Media,
}

#[derive(Debug, Clone, Copy)]
pub struct ClipView<'a> {
    pub clip: &'a Clip,
    pub source: Option<Source<'a>>,
}

pub struct TrackView<'a> {
    pub track: &'a Track,
    pub clips: Vec<ClipView<'a>>,
}

pub struct Timeline<'a> {
    pub sequence: &'a Sequence,
    pub rate: Rate,
    pub tracks: Vec<TrackView<'a>>,
}

impl<'a> Timeline<'a> {
    pub fn new(project: &'a Project, sequence: &'a Sequence) -> Self {
        let sources: HashMap<&str, Source<'a>> = project
            .media
            .iter()
            .enumerate()
            .map(|(index, media)| (media.id.as_str(), Source { index, media }))
            .collect();
        let tracks = sequence
            .tracks
            .iter()
            .map(|track| track_view(track, &sources))
            .collect();
        Self {
            sequence,
            rate: Rate::of(sequence),
            tracks,
        }
    }
}

impl<'a> ClipView<'a> {
    pub fn name(self) -> &'a str {
        if self.clip.name.is_empty() {
            self.source.map_or("", |source| source.media.name.as_str())
        } else {
            self.clip.name.as_str()
        }
    }

    pub fn source_out_us(self) -> i64 {
        self.clip.source_in_us + consumed_us(self.clip)
    }
}

pub fn mean_speed(clip: &Clip) -> f32 {
    if !is_keyed(clip) || clip.duration_us <= 0 {
        return clip.speed;
    }
    (consumed_us(clip) as f64 / clip.duration_us as f64) as f32
}

fn consumed_us(clip: &Clip) -> i64 {
    if is_keyed(clip) {
        return source_span(clip, clip.duration_us);
    }
    (clip.duration_us as f64 * f64::from(clip.speed)).round() as i64
}

fn track_view<'a>(track: &'a Track, sources: &HashMap<&str, Source<'a>>) -> TrackView<'a> {
    let mut clips: Vec<&'a Clip> = track.clips.iter().collect();
    clips.sort_by_key(|clip| clip.start_us);
    let clips = clips
        .into_iter()
        .map(|clip| ClipView {
            clip,
            source: clip
                .media_id
                .as_deref()
                .and_then(|id| sources.get(id))
                .copied(),
        })
        .collect();
    TrackView { track, clips }
}
