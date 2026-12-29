use crate::model::{Clip, Project, Track, TrackKind};

use super::tracks::active_tracks;

pub fn overlay_track(
    project: &Project,
    clip: &Clip,
    selected_track_id: Option<&str>,
) -> Option<usize> {
    let tracks = active_tracks(project);
    let free = free_video_tracks(tracks, clip);
    first_matching(&free, |index| {
        Some(tracks[index].id.as_str()) == selected_track_id
    })
    .or_else(|| first_matching(&free, |index| carries_kind(&tracks[index], clip)))
    .or_else(|| free.first().copied())
}

fn first_matching(free: &[usize], matches: impl Fn(usize) -> bool) -> Option<usize> {
    free.iter().copied().find(|&index| matches(index))
}

fn free_video_tracks(tracks: &[Track], clip: &Clip) -> Vec<usize> {
    let videos: Vec<usize> = (0..tracks.len())
        .filter(|&index| tracks[index].kind == TrackKind::Video)
        .collect();
    let highest_occupied = videos
        .iter()
        .rposition(|&index| occupies(&tracks[index], clip));
    videos
        .into_iter()
        .skip(highest_occupied.map_or(0, |position| position + 1))
        .filter(|&index| !tracks[index].locked)
        .collect()
}

fn occupies(track: &Track, clip: &Clip) -> bool {
    track.clips.iter().any(|other| overlaps(other, clip))
}

fn carries_kind(track: &Track, clip: &Clip) -> bool {
    track.clips.iter().any(|other| other.kind == clip.kind)
}

fn overlaps(existing: &Clip, candidate: &Clip) -> bool {
    existing.start_us < candidate.end_us() && existing.end_us() > candidate.start_us
}
