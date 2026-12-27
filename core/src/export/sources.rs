use crate::model::{Clip, ClipKind, Media, Project, Track};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Source {
    pub name: String,
    pub uri: String,
}

pub fn needed_media_ids(project: &Project) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for clip in active_clips(project).filter(|clip| clip.kind == ClipKind::Media) {
        if let Some(id) = clip.media_id.as_deref()
            && !ids.iter().any(|known| known == id)
        {
            ids.push(id.to_owned());
        }
    }
    ids
}

pub fn needed(project: &Project) -> Vec<Source> {
    needed_media_ids(project)
        .iter()
        .map(|id| source_of(project, id))
        .collect()
}

pub fn missing(project: &Project, readable: &[String]) -> Vec<Source> {
    needed_media_ids(project)
        .iter()
        .filter_map(|id| missing_source(project, id, readable))
        .collect()
}

fn missing_source(project: &Project, id: &str, readable: &[String]) -> Option<Source> {
    let Some(media) = find_media(project, id) else {
        return Some(unknown_source(id));
    };
    let available = !media.offline && readable.contains(&media.uri);
    (!available).then(|| source_of_media(media))
}

fn source_of(project: &Project, id: &str) -> Source {
    find_media(project, id).map_or_else(|| unknown_source(id), source_of_media)
}

fn unknown_source(id: &str) -> Source {
    Source {
        name: id.to_owned(),
        uri: id.to_owned(),
    }
}

fn source_of_media(media: &Media) -> Source {
    let name = if media.name.trim().is_empty() {
        &media.uri
    } else {
        &media.name
    };
    Source {
        name: name.clone(),
        uri: media.uri.clone(),
    }
}

fn find_media<'a>(project: &'a Project, id: &str) -> Option<&'a Media> {
    project.media.iter().find(|media| media.id == id)
}

fn active_clips(project: &Project) -> impl Iterator<Item = &Clip> {
    active_tracks(project)
        .iter()
        .flat_map(|track: &Track| track.clips.iter())
        .filter(|clip| clip.enabled)
}

fn active_tracks(project: &Project) -> &[Track] {
    match project.sequence(&project.active_sequence_id) {
        Some(sequence) => &sequence.tracks,
        None => &[],
    }
}
