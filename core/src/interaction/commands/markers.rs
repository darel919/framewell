use super::Span;
use crate::edit::TimelineEdit;
use crate::model::{Marker, Us};

pub fn marker_edits(
    markers: &[Marker],
    removed: &[Span],
    inserted: &[(Us, Us)],
) -> Vec<TimelineEdit> {
    let merged = merge(removed);
    markers
        .iter()
        .filter_map(|marker| {
            let time_us = marker.time_us - removed_before(&merged, marker.time_us)
                + inserted_before(inserted, marker.time_us);
            (time_us != marker.time_us).then(|| TimelineEdit::UpdateMarker {
                marker: Marker {
                    time_us,
                    ..marker.clone()
                },
            })
        })
        .collect()
}

fn merge(ranges: &[Span]) -> Vec<Span> {
    let mut sorted = ranges.to_vec();
    sorted.sort_by_key(|range| range.start_us);
    let mut merged: Vec<Span> = Vec::new();
    for range in sorted {
        let overlaps = merged
            .last()
            .is_some_and(|last| range.start_us <= last.end_us);
        match merged.last_mut().filter(|_| overlaps) {
            Some(last) => last.end_us = last.end_us.max(range.end_us),
            None => merged.push(range),
        }
    }
    merged
}

fn removed_before(ranges: &[Span], time_us: Us) -> Us {
    ranges
        .iter()
        .map(|range| (time_us.min(range.end_us) - range.start_us).max(0))
        .sum()
}

fn inserted_before(inserts: &[(Us, Us)], time_us: Us) -> Us {
    inserts
        .iter()
        .filter(|(at_us, _)| *at_us <= time_us)
        .map(|(_, shift_us)| *shift_us)
        .sum()
}
