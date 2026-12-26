use crate::model::{Clip, Marker, Project, Sequence, Track};
use std::collections::HashMap;

pub fn copy_sequence(
    project: &mut Project,
    source: &Sequence,
    id: String,
    name: String,
) -> Sequence {
    let tracks = copy_tracks(project, &source.tracks);
    let markers = source
        .markers
        .iter()
        .map(|marker| Marker {
            id: project.alloc_id("marker"),
            ..marker.clone()
        })
        .collect();
    Sequence {
        id,
        name,
        fps_num: source.fps_num,
        fps_den: source.fps_den,
        width: source.width,
        height: source.height,
        tracks,
        markers,
        revision: 0,
        colour_policy: source.colour_policy.clone(),
    }
}

fn copy_tracks(project: &mut Project, source: &[Track]) -> Vec<Track> {
    let track_ids: Vec<String> = source.iter().map(|_| project.alloc_id("track")).collect();
    let renamed: HashMap<&str, &str> = source
        .iter()
        .zip(&track_ids)
        .map(|(track, id)| (track.id.as_str(), id.as_str()))
        .collect();
    let mut links = HashMap::new();
    source
        .iter()
        .zip(&track_ids)
        .map(|(track, track_id)| copy_track(project, track, track_id, &renamed, &mut links))
        .collect()
}

fn copy_track(
    project: &mut Project,
    track: &Track,
    id: &str,
    renamed: &HashMap<&str, &str>,
    links: &mut HashMap<String, String>,
) -> Track {
    let ducking = track.ducking.clone().map(|mut ducking| {
        if let Some(source) = renamed.get(ducking.source_track_id.as_str()) {
            ducking.source_track_id = (*source).to_owned();
        }
        ducking
    });
    let clips = track
        .clips
        .iter()
        .map(|clip| copy_clip(project, clip, links))
        .collect();
    Track {
        id: id.to_owned(),
        clips,
        ducking,
        ..track.clone()
    }
}

fn copy_clip(project: &mut Project, clip: &Clip, links: &mut HashMap<String, String>) -> Clip {
    let id = project.alloc_id("clip");
    let link_id = clip.link_id.as_ref().map(|link| {
        links
            .entry(link.clone())
            .or_insert_with(|| project.alloc_id("link"))
            .clone()
    });
    Clip {
        id,
        link_id,
        ..clip.clone()
    }
}
