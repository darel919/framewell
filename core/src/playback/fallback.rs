use crate::model::{Project, Us};
use crate::reference::timeline::segment::Segment;
use crate::reference::timeline::segmenter::track_segments;
use crate::reference::timeline::selection::{TrackList, track_list};
use crate::render::output::frame_duration_us;
use serde::Serialize;

use super::tracks::active_tracks;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cover {
    pub track_index: Option<usize>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub hidden_layer_count: usize,
    #[serde(flatten)]
    pub segment: Segment,
}

struct Layer {
    track_index: usize,
    segments: Vec<Segment>,
}

pub fn covers(
    project: &Project,
    window_start_us: Us,
    window_end_us: Us,
) -> Result<Vec<Cover>, String> {
    let layers = collect_layers(project, window_start_us, window_end_us)?;
    let mut cuts: Vec<Us> = layers
        .iter()
        .flat_map(|layer| layer.segments.iter().flat_map(|&segment| bounds(segment)))
        .collect();
    cuts.extend([window_start_us, window_end_us]);
    cuts.sort_unstable();
    cuts.dedup();
    let intervals = cuts.windows(2).map(|p| topmost(&layers, p[0], p[1]));
    Ok(intervals.collect())
}

pub fn playback_covers(
    project: &Project,
    window_start_us: Us,
    window_end_us: Us,
    with_tail: bool,
) -> Result<Vec<Cover>, String> {
    if crate::retime::has_reverse_picture(project) {
        return Err("This playback route cannot render reverse video.".to_owned());
    }
    covers(
        project,
        window_start_us,
        window_end_us + tail_us(project, with_tail),
    )
}

pub fn tail_us(project: &Project, with_tail: bool) -> Us {
    match (with_tail, project.sequence(&project.active_sequence_id)) {
        (true, Some(sequence)) => frame_duration_us(sequence),
        _ => 0,
    }
}

fn collect_layers(
    project: &Project,
    window_start_us: Us,
    window_end_us: Us,
) -> Result<Vec<Layer>, String> {
    let tracks = active_tracks(project);
    let mut layers = Vec::new();
    for track_index in track_list(project, TrackList::VisibleVideo) {
        let segments = track_segments(
            project,
            &tracks[track_index].id,
            window_start_us,
            window_end_us,
        )?;
        layers.push(Layer {
            track_index,
            segments,
        });
    }
    Ok(layers)
}

fn topmost(layers: &[Layer], from_us: Us, to_us: Us) -> Cover {
    let hidden_layer_count = layers
        .iter()
        .filter(|layer| covering(layer, from_us, to_us).is_some())
        .count()
        .saturating_sub(1);
    let mut cover = layers
        .iter()
        .rev()
        .find_map(|layer| covering(layer, from_us, to_us))
        .unwrap_or(Cover {
            track_index: None,
            hidden_layer_count: 0,
            segment: Segment::Gap {
                start_us: from_us,
                end_us: to_us,
                black: true,
            },
        });
    cover.hidden_layer_count = hidden_layer_count;
    cover
}

fn covering(layer: &Layer, from_us: Us, to_us: Us) -> Option<Cover> {
    layer
        .segments
        .iter()
        .find(|&&segment| spans(segment, from_us, to_us))
        .map(|&segment| Cover {
            track_index: Some(layer.track_index),
            hidden_layer_count: 0,
            segment: retimed(segment, from_us, to_us),
        })
}

fn is_zero(value: &usize) -> bool {
    *value == 0
}

fn spans(segment: Segment, from_us: Us, to_us: Us) -> bool {
    let [start_us, end_us] = bounds(segment);
    !matches!(segment, Segment::Gap { .. }) && start_us <= from_us && end_us >= to_us
}

pub fn bounds(segment: Segment) -> [Us; 2] {
    match segment {
        Segment::Clip {
            start_us, end_us, ..
        } => [start_us, end_us],
        Segment::Title {
            start_us, end_us, ..
        } => [start_us, end_us],
        Segment::Generator {
            start_us, end_us, ..
        } => [start_us, end_us],
        Segment::Gap {
            start_us, end_us, ..
        } => [start_us, end_us],
    }
}

fn retimed(segment: Segment, from_us: Us, to_us: Us) -> Segment {
    match segment {
        Segment::Clip { clip_index, .. } => Segment::Clip {
            start_us: from_us,
            end_us: to_us,
            clip_index,
        },
        Segment::Title { clip_index, .. } => Segment::Title {
            start_us: from_us,
            end_us: to_us,
            clip_index,
        },
        Segment::Generator { clip_index, .. } => Segment::Generator {
            start_us: from_us,
            end_us: to_us,
            clip_index,
        },
        Segment::Gap { .. } => Segment::Gap {
            start_us: from_us,
            end_us: to_us,
            black: true,
        },
    }
}
