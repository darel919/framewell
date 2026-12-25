//! Layer stack for layered preview and export: every picture that covers an interval,
//! bottom track first. The compositor in `render::gpu` blends this list in order.

use crate::model::{BlendMode, Project, Us};
use crate::reference::timeline::segment::Segment;
use serde::Serialize;

use super::fallback::{Layer, collect_layers, covering};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StackLayer {
    pub track_index: usize,
    pub clip_index: usize,
    pub opacity: f32,
    pub blend: BlendMode,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StackInterval {
    pub start_us: Us,
    pub end_us: Us,
    /// Bottom first. Empty when nothing covers the interval, which renders as black.
    pub layers: Vec<StackLayer>,
}

pub fn layer_stack(
    project: &Project,
    window_start_us: Us,
    window_end_us: Us,
) -> Result<Vec<StackInterval>, String> {
    let layers = collect_layers(project, window_start_us, window_end_us)?;
    let cuts = interval_cuts(&layers, window_start_us, window_end_us);
    let tracks = super::tracks::active_tracks(project);
    Ok(cuts
        .windows(2)
        .map(|pair| {
            let (start_us, end_us) = (pair[0], pair[1]);
            let stack = layers
                .iter()
                .filter_map(|layer| covering(layer, start_us, end_us).map(|cover| (layer, cover)))
                .filter_map(|(layer, cover)| {
                    let (Segment::Clip { clip_index, .. }
                    | Segment::Title { clip_index, .. }
                    | Segment::Generator { clip_index, .. }) = cover.segment
                    else {
                        return None;
                    };
                    let clip = tracks.get(layer.track_index)?.clips.get(clip_index)?;
                    Some(StackLayer {
                        track_index: layer.track_index,
                        clip_index,
                        opacity: clip.transform.opacity,
                        blend: clip.blend_mode,
                    })
                })
                .collect();
            StackInterval {
                start_us,
                end_us,
                layers: stack,
            }
        })
        .collect())
}

fn interval_cuts(layers: &[Layer], window_start_us: Us, window_end_us: Us) -> Vec<Us> {
    let mut cuts: Vec<Us> = layers
        .iter()
        .flat_map(|layer| {
            layer
                .segments
                .iter()
                .flat_map(|segment| segment_bounds(*segment))
        })
        .collect();
    cuts.extend([window_start_us, window_end_us]);
    cuts.sort_unstable();
    cuts.dedup();
    cuts
}

fn segment_bounds(segment: Segment) -> [Us; 2] {
    match segment {
        Segment::Clip {
            start_us, end_us, ..
        }
        | Segment::Title {
            start_us, end_us, ..
        }
        | Segment::Generator {
            start_us, end_us, ..
        }
        | Segment::Gap {
            start_us, end_us, ..
        } => [start_us, end_us],
    }
}
