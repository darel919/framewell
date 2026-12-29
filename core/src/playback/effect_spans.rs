use crate::model::{Clip, ClipKind, Project, Track, TrackKind, Us};
use crate::playback::effect_health::{faulted_stages, unavailable_effects};
use crate::playback::fallback::{Cover, bounds, covers};
use crate::playback::tracks::active_tracks;
use crate::reference::timeline::segment::Segment;
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnavailableSpan {
    pub start_us: Us,
    pub end_us: Us,
    pub effects: Vec<String>,
}

pub fn unavailable_spans(
    project: &Project,
    fallback_active: bool,
) -> Result<Vec<UnavailableSpan>, String> {
    if !fallback_active {
        return Ok(fault_spans(active_tracks(project)));
    }
    let end_us = project
        .sequence(&project.active_sequence_id)
        .map_or(0, |sequence| sequence.duration_us());
    let tracks = active_tracks(project);
    let spans: Vec<UnavailableSpan> = covers(project, 0, end_us)?
        .iter()
        .filter_map(|cover| unavailable_span(tracks, cover, fallback_active))
        .collect();
    Ok(spans)
}

fn unavailable_span(
    tracks: &[Track],
    cover: &Cover,
    fallback_active: bool,
) -> Option<UnavailableSpan> {
    let track_index = cover.track_index?;
    let clip = covered_clip(tracks, track_index, cover.segment)?;
    let [start_us, end_us] = bounds(cover.segment);
    let above = adjustments_above(tracks, track_index, start_us, end_us);
    let effects: Vec<_> = unavailable_effects(clip, fallback_active, &above)
        .into_iter()
        .map(str::to_owned)
        .collect();
    (!effects.is_empty()).then_some(UnavailableSpan {
        start_us,
        end_us,
        effects,
    })
}

fn covered_clip(tracks: &[Track], track_index: usize, segment: Segment) -> Option<&Clip> {
    let clip_index = match segment {
        Segment::Clip { clip_index, .. }
        | Segment::Title { clip_index, .. }
        | Segment::Generator { clip_index, .. } => clip_index,
        Segment::Gap { .. } => return None,
    };
    tracks.get(track_index)?.clips.get(clip_index)
}

fn adjustments_above(tracks: &[Track], track_index: usize, start_us: Us, end_us: Us) -> Vec<Clip> {
    tracks[track_index + 1..]
        .iter()
        .filter(|track| track.kind == TrackKind::Video && !track.mute)
        .flat_map(|track| &track.clips)
        .filter(|clip| {
            clip.enabled
                && clip.kind == ClipKind::Adjustment
                && clip.start_us < end_us
                && clip.end_us() > start_us
        })
        .cloned()
        .collect()
}

fn fault_spans(tracks: &[Track]) -> Vec<UnavailableSpan> {
    tracks
        .iter()
        .filter(|track| track.kind == TrackKind::Video && !track.mute)
        .flat_map(|track| &track.clips)
        .filter(|clip| clip.enabled)
        .filter_map(|clip| {
            let mut effects = faulted_stages(clip);
            if effects.is_empty() {
                return None;
            }
            if effects.iter().any(|stage| {
                matches!(
                    stage.as_str(),
                    "program" | "clipVisual" | "adjustmentVisual"
                )
            }) {
                effects = unavailable_effects(clip, true, &[])
                    .into_iter()
                    .map(str::to_owned)
                    .collect();
            }
            (!effects.is_empty()).then_some(UnavailableSpan {
                start_us: clip.start_us,
                end_us: clip.end_us(),
                effects,
            })
        })
        .collect()
}
