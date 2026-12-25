use crate::model::{Marker, Track, Us};
use std::collections::HashSet;

pub fn snap_points(
    tracks: &[Track],
    markers: &[Marker],
    excluded: &HashSet<String>,
    playhead_us: Us,
) -> Vec<Us> {
    let mut points = vec![0, playhead_us];
    points.extend(markers.iter().map(|marker| marker.time_us));
    for clip in tracks
        .iter()
        .flat_map(|track| &track.clips)
        .filter(|clip| !excluded.contains(&clip.id))
    {
        points.push(clip.start_us);
        points.push(clip.end_us());
    }
    points
}

pub fn snap_delta(edges: &[Us], points: &[Us], delta_us: Us, threshold_us: Us) -> Us {
    let nearest = edges
        .iter()
        .flat_map(|edge| points.iter().map(move |point| point.saturating_sub(*edge)))
        .min_by_key(|adjust| adjust.saturating_abs());
    match nearest {
        Some(adjust) if adjust.saturating_abs() <= threshold_us => delta_us + adjust,
        _ => delta_us,
    }
}
