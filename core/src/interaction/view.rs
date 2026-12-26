use crate::model::{Clip, Marker, Project, Track, Us};

pub fn tracks(project: &Project) -> &[Track] {
    match project.sequence(&project.active_sequence_id) {
        Some(sequence) => sequence.tracks.as_slice(),
        None => &[],
    }
}

pub fn markers(project: &Project) -> &[Marker] {
    match project.sequence(&project.active_sequence_id) {
        Some(sequence) => sequence.markers.as_slice(),
        None => &[],
    }
}

pub fn clip<'a>(tracks: &'a [Track], clip_id: &str) -> Option<&'a Clip> {
    all_clips(tracks).find(|clip| clip.id == clip_id)
}

pub fn track_of<'a>(tracks: &'a [Track], clip_id: &str) -> Option<&'a Track> {
    tracks
        .iter()
        .find(|track| track.clips.iter().any(|clip| clip.id == clip_id))
}

pub fn all_clips(tracks: &[Track]) -> impl Iterator<Item = &Clip> {
    tracks.iter().flat_map(|track| &track.clips)
}

pub fn editable_clips(tracks: &[Track]) -> impl Iterator<Item = &Clip> {
    tracks
        .iter()
        .filter(|track| !track.locked)
        .flat_map(|track| &track.clips)
}

pub fn placed<'a>(tracks: &'a [Track], clip_ids: &[String]) -> Vec<(&'a Track, &'a Clip)> {
    tracks
        .iter()
        .flat_map(|track| track.clips.iter().map(move |clip| (track, clip)))
        .filter(|(_, clip)| clip_ids.contains(&clip.id))
        .collect()
}

pub fn covers(clip: &Clip, at_us: Us) -> bool {
    clip.start_us <= at_us && at_us < clip.end_us()
}
