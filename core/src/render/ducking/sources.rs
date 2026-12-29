use crate::model::{Clip, ClipKind, Keyframe, Project, TrackKind, Us};
use crate::reference::timeline::{classify, source};
use crate::render::output::active_sequence;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourcesRequest {
    project: Box<Project>,
    source_track_id: String,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub media_id: String,
    pub identity: String,
    pub start_us: Us,
    pub end_us: Us,
    pub source_in_us: Us,
    pub speed: f32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub speed_keys: Vec<Keyframe>,
}

pub fn sources(request: SourcesRequest) -> Result<Vec<Source>, String> {
    track_sources(&request.project, &request.source_track_id)
}

pub fn track_sources(project: &Project, source_track_id: &str) -> Result<Vec<Source>, String> {
    let sequence = active_sequence(project)?;
    let found = sequence
        .tracks
        .iter()
        .find(|track| track.id == source_track_id);
    Ok(found.map_or_else(Vec::new, |track| {
        track
            .clips
            .iter()
            .filter_map(|clip| source_of(project, clip))
            .collect()
    }))
}

fn source_of(project: &Project, clip: &Clip) -> Option<Source> {
    if !clip.enabled || clip.reversed || clip.kind != ClipKind::Media {
        return None;
    }
    let media = project
        .media
        .iter()
        .find(|media| Some(&media.id) == clip.media_id.as_ref())?;
    if media.offline || !classify::carries(TrackKind::Audio, media) {
        return None;
    }
    Some(Source {
        media_id: media.id.clone(),
        identity: media.edge_hash.clone(),
        start_us: clip.start_us,
        end_us: clip.end_us(),
        source_in_us: clip.source_in_us,
        speed: source::playback_speed(clip),
        speed_keys: clip.speed_keys.clone(),
    })
}
