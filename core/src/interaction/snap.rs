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

pub struct Snapped {
    pub delta_us: Us,
    pub lock_us: Option<Us>,
}

impl Snapped {
    pub fn unlocked(delta_us: Us) -> Self {
        Self {
            delta_us,
            lock_us: None,
        }
    }

    pub fn limited_to(self, delta_us: Us) -> Self {
        let lock_us = self.lock_us.filter(|_| delta_us == self.delta_us);
        Self { delta_us, lock_us }
    }
}

pub fn snap_delta(edges: &[Us], points: &[Us], delta_us: Us, threshold_us: Us) -> Snapped {
    let nearest = edges
        .iter()
        .flat_map(|edge| {
            points
                .iter()
                .map(move |point| (*point, point.saturating_sub(*edge)))
        })
        .min_by_key(|(_, adjust)| adjust.saturating_abs());
    match nearest {
        Some((point, adjust)) if adjust.saturating_abs() <= threshold_us => Snapped {
            delta_us: delta_us + adjust,
            lock_us: Some(point),
        },
        _ => Snapped::unlocked(delta_us),
    }
}
