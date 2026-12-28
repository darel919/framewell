use crate::edit::{ClipPlacement, TimelineEdit};
use crate::interaction::view;
use crate::model::{Clip, Media, MediaKind, NewVisualClipSize, Project, Track, TrackKind, Us};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub enum PlaceMode {
    Insert,
    Overwrite,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceRequest {
    project: Project,
    media: Media,
    selected_track_id: Option<String>,
    source_in_us: Us,
    duration_us: Us,
    at_us: Us,
    mode: PlaceMode,
    app_default_size: NewVisualClipSize,
    link_id: String,
    new_video_track_id: String,
    new_audio_track_id: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NewTrack {
    pub kind: TrackKind,
    pub number: usize,
    pub id: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourcePlan {
    new_tracks: Vec<NewTrack>,
    commands: Vec<TimelineEdit>,
}

pub fn plan_source(request: SourceRequest) -> SourcePlan {
    let kinds = track_kinds(&request.media);
    let link = (kinds.len() > 1).then(|| request.link_id.clone());
    let mut new_tracks = Vec::new();
    let mut placements = Vec::new();
    for kind in kinds {
        let track_id = target_track(&request, kind, &mut new_tracks);
        let clip = source_clip(&request, kind, link.clone());
        placements.push(ClipPlacement { track_id, clip });
    }
    SourcePlan {
        new_tracks,
        commands: vec![placement_edit(request.mode, request.at_us, placements)],
    }
}

fn track_kinds(media: &Media) -> Vec<TrackKind> {
    match media.kind {
        MediaKind::Audio => vec![TrackKind::Audio],
        MediaKind::Image => vec![TrackKind::Video],
        MediaKind::Video if media.has_audio => vec![TrackKind::Video, TrackKind::Audio],
        MediaKind::Video => vec![TrackKind::Video],
    }
}

fn target_track(
    request: &SourceRequest,
    kind: TrackKind,
    new_tracks: &mut Vec<NewTrack>,
) -> String {
    let tracks = view::tracks(&request.project);
    if let Some(id) = existing_track(tracks, request.selected_track_id.as_deref(), kind) {
        return id;
    }
    let id = match kind {
        TrackKind::Video => request.new_video_track_id.clone(),
        TrackKind::Audio => request.new_audio_track_id.clone(),
    };
    let number = next_track_number(&request.project, kind);
    new_tracks.push(NewTrack {
        kind,
        number,
        id: id.clone(),
    });
    id
}

pub fn next_track_number(project: &Project, kind: TrackKind) -> usize {
    view::tracks(project)
        .iter()
        .filter(|track| track.kind == kind)
        .count()
        + 1
}

fn existing_track(tracks: &[Track], selected: Option<&str>, kind: TrackKind) -> Option<String> {
    tracks
        .iter()
        .find(|track| usable(track, kind) && Some(track.id.as_str()) == selected)
        .or_else(|| tracks.iter().find(|track| usable(track, kind)))
        .map(|track| track.id.clone())
}

pub(super) fn usable(track: &Track, kind: TrackKind) -> bool {
    track.kind == kind && !track.locked
}

fn source_clip(request: &SourceRequest, kind: TrackKind, link_id: Option<String>) -> Clip {
    let detached_audio = link_id.is_some() && kind == TrackKind::Video;
    let mut clip = media_clip(
        &request.media,
        request.at_us,
        request.duration_us,
        request.source_in_us,
    );
    if kind == TrackKind::Video {
        super::size::apply(
            &mut clip,
            &request.project,
            &request.media,
            request.app_default_size,
        );
    }
    Clip {
        detached_audio,
        link_id,
        ..clip
    }
}

pub(super) fn media_clip(media: &Media, start_us: Us, duration_us: Us, source_in_us: Us) -> Clip {
    Clip {
        media_id: Some(media.id.clone()),
        name: media.name.clone(),
        start_us,
        duration_us,
        source_in_us,
        ..Clip::default()
    }
}

fn placement_edit(mode: PlaceMode, at_us: Us, placements: Vec<ClipPlacement>) -> TimelineEdit {
    match mode {
        PlaceMode::Insert => TimelineEdit::InsertClips { at_us, placements },
        PlaceMode::Overwrite => TimelineEdit::OverwriteClips { at_us, placements },
    }
}
