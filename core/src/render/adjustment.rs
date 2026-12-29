use crate::model::{ClipKind, Project, Sequence, Track, Us};
use crate::reference::timeline::segment::Segment;
use crate::reference::timeline::segmenter::track_segments;
use crate::render::output::active_sequence;
use serde::{Deserialize, Serialize};
use std::ops::Range;

pub fn adjustment_targets(adjustment_layer: usize, layer_count: usize) -> Range<usize> {
    0..adjustment_layer.min(layer_count)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Placement {
    pub layer: usize,
    pub clip_index: usize,
    pub start_us: Us,
    pub end_us: Us,
    pub straight_input: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanRequest {
    project: Box<Project>,
    video_track_ids: Vec<String>,
    window_start_us: Us,
    window_end_us: Us,
    effects: bool,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub composed: Vec<Placement>,
    pub per_layer: Vec<Placement>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BeneathRequest {
    placements: Vec<Placement>,
    layer: usize,
    start_us: Us,
    end_us: Us,
    clip_output: bool,
}

pub fn plan(request: PlanRequest) -> Result<Plan, String> {
    if !request.effects {
        return Ok(Plan {
            composed: Vec::new(),
            per_layer: Vec::new(),
        });
    }
    let sequence = active_sequence(&request.project)?;
    let tracks = request
        .video_track_ids
        .iter()
        .map(|id| find_track(sequence, id))
        .collect::<Result<Vec<_>, _>>()?;
    let segments = request
        .video_track_ids
        .iter()
        .map(|id| {
            track_segments(
                &request.project,
                id,
                request.window_start_us,
                request.window_end_us,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    let placed: Vec<Placement> = tracks
        .iter()
        .enumerate()
        .flat_map(|(layer, track)| adjustments_of(layer, track))
        .collect();
    let (mut composed, per_layer): (Vec<Placement>, Vec<Placement>) = placed
        .into_iter()
        .partition(|placement| !covered_above(placement, &segments));
    for (index, placement) in composed.iter_mut().enumerate() {
        placement.straight_input = index > 0;
    }
    Ok(Plan {
        composed,
        per_layer,
    })
}

pub fn beneath(request: BeneathRequest) -> Vec<Placement> {
    let BeneathRequest {
        placements,
        layer,
        start_us,
        end_us,
        clip_output,
    } = request;
    placements
        .into_iter()
        .filter(|placement| {
            placement.layer > layer && placement.start_us < end_us && placement.end_us > start_us
        })
        .enumerate()
        .map(|(index, placement)| Placement {
            straight_input: clip_output || index > 0,
            ..placement
        })
        .collect()
}

fn find_track<'a>(sequence: &'a Sequence, id: &str) -> Result<&'a Track, String> {
    sequence
        .tracks
        .iter()
        .find(|track| track.id == id)
        .ok_or_else(|| format!("track {id} is missing"))
}

fn adjustments_of(layer: usize, track: &Track) -> Vec<Placement> {
    track
        .clips
        .iter()
        .enumerate()
        .filter(|(_, clip)| clip.enabled && clip.kind == ClipKind::Adjustment)
        .map(|(clip_index, clip)| Placement {
            layer,
            clip_index,
            start_us: clip.start_us,
            end_us: clip.end_us(),
            straight_input: false,
        })
        .collect()
}

fn covered_above(placement: &Placement, segments: &[Vec<Segment>]) -> bool {
    segments.iter().skip(placement.layer + 1).any(|layer| {
        layer.iter().any(|segment| {
            occupies(segment) && overlaps(segment, placement.start_us, placement.end_us)
        })
    })
}

fn occupies(segment: &Segment) -> bool {
    match segment {
        Segment::Clip { .. } | Segment::Title { .. } | Segment::Generator { .. } => true,
        Segment::Gap { black, .. } => *black,
    }
}

fn overlaps(segment: &Segment, start_us: Us, end_us: Us) -> bool {
    let (segment_start, segment_end) = span(segment);
    segment_start < end_us && segment_end > start_us
}

fn span(segment: &Segment) -> (Us, Us) {
    match *segment {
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
        } => (start_us, end_us),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn media3_places_only_enabled_adjustments_and_keeps_original_clip_indices() {
        let request = serde_json::from_value(json!({
            "project": {
                "activeSequenceId": "main",
                "sequences": [{"id": "main", "tracks": [{"id": "v", "clips": [
                    {"id": "disabled", "kind": "adjustment", "durationUs": 100, "enabled": false},
                    {"id": "enabled", "kind": "adjustment", "startUs": 100, "durationUs": 100}
                ]}]}]
            },
            "videoTrackIds": ["v"],
            "windowStartUs": 0,
            "windowEndUs": 200,
            "effects": true
        }))
        .expect("adjustment plan request");
        let plan = plan(request).expect("adjustment plan");
        assert_eq!(
            plan.composed,
            vec![Placement {
                layer: 0,
                clip_index: 1,
                start_us: 100,
                end_us: 200,
                straight_input: false,
            }]
        );
        assert!(plan.per_layer.is_empty());
    }
}
