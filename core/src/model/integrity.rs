use super::{Project, Sequence};
use std::collections::HashSet;

pub fn validate(project: &Project) -> Result<(), &'static str> {
    ensure_sequences(project)?;
    ensure_media(project)?;
    ensure_unique_contents(project)
}

fn ensure_sequences(project: &Project) -> Result<(), &'static str> {
    if project.sequences.is_empty() {
        return Err("a project needs at least one sequence");
    }
    let mut ids = HashSet::new();
    for sequence in &project.sequences {
        if sequence.id.is_empty() || !ids.insert(sequence.id.as_str()) {
            return Err("sequence ids must be unique and not empty");
        }
        if !sequence.colour_policy.is_supported() {
            return Err("unsupported required sequence colour policy");
        }
        if sequence.fps_num == 0 || sequence.fps_den == 0 {
            return Err("sequence frame rate must be positive");
        }
        if sequence.width == 0 || sequence.height == 0 {
            return Err("sequence frame size must be positive");
        }
    }
    if !ids.contains(project.active_sequence_id.as_str()) {
        return Err("the active sequence does not exist");
    }
    Ok(())
}

fn ensure_media(project: &Project) -> Result<(), &'static str> {
    let mut ids = HashSet::new();
    if !project
        .media
        .iter()
        .all(|media| ids.insert(media.id.as_str()))
    {
        return Err("media ids must be unique");
    }
    let clips_reference_media = project
        .all_tracks()
        .flat_map(|track| &track.clips)
        .filter_map(|clip| clip.media_id.as_deref())
        .all(|id| ids.contains(id));
    let takes_reference_media = project
        .all_tracks()
        .flat_map(|track| &track.clips)
        .filter_map(|clip| clip.voiceover.as_ref())
        .flat_map(|group| &group.takes)
        .all(|take| ids.contains(take.media_id.as_str()));
    if !takes_reference_media {
        return Err("a voiceover take references media that is not in the project");
    }
    if !clips_reference_media {
        return Err("a clip references media that is not in the project");
    }
    Ok(())
}

fn ensure_unique_contents(project: &Project) -> Result<(), &'static str> {
    project.sequences.iter().try_for_each(ensure_unique_ids)
}

fn ensure_unique_ids(sequence: &Sequence) -> Result<(), &'static str> {
    let tracks = sequence.tracks.iter().map(|track| track.id.as_str());
    let clips = sequence
        .tracks
        .iter()
        .flat_map(|track| &track.clips)
        .map(|clip| clip.id.as_str());
    let markers = sequence.markers.iter().map(|marker| marker.id.as_str());
    if !all_unique(tracks) {
        return Err("track ids must be unique within a sequence");
    }
    if !all_unique(clips) {
        return Err("clip ids must be unique within a sequence");
    }
    if !all_unique(markers) {
        return Err("marker ids must be unique within a sequence");
    }
    Ok(())
}

fn all_unique<'a>(ids: impl Iterator<Item = &'a str>) -> bool {
    let mut seen = HashSet::new();
    ids.into_iter().all(|id| seen.insert(id))
}
