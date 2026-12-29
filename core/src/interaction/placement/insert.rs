use super::source::{NewTrack, media_clip, next_track_number, usable};
use crate::edit::TimelineEdit;
use crate::interaction::view;
use crate::model::{Clip, Media, MediaKind, NewVisualClipSize, Project, Track, TrackKind, Us};
use serde::{Deserialize, Serialize};

const STILL_DURATION_US: Us = 5_000_000;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InsertRequest {
    project: Project,
    media_id: String,
    selected_track_id: Option<String>,
    source_in_us: Us,
    duration_us: Option<Us>,
    app_default_size: NewVisualClipSize,
    link_id: String,
    new_audio_track_id: String,
}

#[derive(Debug, Serialize)]
#[serde(
    tag = "status",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum InsertPlan {
    MissingMedia,
    NoFreeTrack {
        kind: TrackKind,
    },
    Ready {
        new_tracks: Vec<NewTrack>,
        commands: Vec<TimelineEdit>,
    },
}

pub fn plan_insert(request: InsertRequest) -> InsertPlan {
    let Some(media) = request
        .project
        .media
        .iter()
        .find(|media| media.id == request.media_id)
    else {
        return InsertPlan::MissingMedia;
    };
    let kind = track_kind(media);
    let Some(track) = target_track(
        view::tracks(&request.project),
        request.selected_track_id.as_deref(),
        kind,
    ) else {
        return InsertPlan::NoFreeTrack { kind };
    };
    let duration_us = request
        .duration_us
        .unwrap_or_else(|| default_duration(media, request.source_in_us));
    let start_us = track.clips.iter().map(Clip::end_us).max().unwrap_or(0);
    let mut clip = media_clip(media, start_us, duration_us, request.source_in_us);
    if kind == TrackKind::Video && media.has_audio {
        linked_insert(&request, track, media, clip)
    } else {
        if kind == TrackKind::Video {
            super::size::apply(&mut clip, &request.project, media, request.app_default_size);
        }
        InsertPlan::Ready {
            new_tracks: Vec::new(),
            commands: vec![TimelineEdit::AddClip {
                track_id: track.id.clone(),
                clip,
            }],
        }
    }
}

fn track_kind(media: &Media) -> TrackKind {
    if media.kind == MediaKind::Audio {
        TrackKind::Audio
    } else {
        TrackKind::Video
    }
}

fn target_track<'a>(
    tracks: &'a [Track],
    selected: Option<&str>,
    kind: TrackKind,
) -> Option<&'a Track> {
    tracks
        .iter()
        .find(|track| usable(track, kind) && Some(track.id.as_str()) == selected)
        .or_else(|| tracks.iter().find(|track| usable(track, kind)))
}

fn default_duration(media: &Media, source_in_us: Us) -> Us {
    if media.duration_us > 0 {
        media.duration_us - source_in_us
    } else {
        STILL_DURATION_US
    }
}

fn linked_insert(request: &InsertRequest, video: &Track, media: &Media, clip: Clip) -> InsertPlan {
    let tracks = view::tracks(&request.project);
    let (new_tracks, audio_track_id) = match free_audio_track(tracks, &clip) {
        Some(track) => (Vec::new(), track.id.clone()),
        None => (
            vec![NewTrack {
                kind: TrackKind::Audio,
                number: next_track_number(&request.project, TrackKind::Audio),
                id: request.new_audio_track_id.clone(),
            }],
            request.new_audio_track_id.clone(),
        ),
    };
    let mut picture = Clip {
        link_id: Some(request.link_id.clone()),
        detached_audio: true,
        ..clip.clone()
    };
    super::size::apply(
        &mut picture,
        &request.project,
        media,
        request.app_default_size,
    );
    let sound = Clip {
        link_id: Some(request.link_id.clone()),
        ..clip
    };
    InsertPlan::Ready {
        new_tracks,
        commands: vec![
            TimelineEdit::AddClip {
                track_id: video.id.clone(),
                clip: picture,
            },
            TimelineEdit::AddClip {
                track_id: audio_track_id,
                clip: sound,
            },
        ],
    }
}

fn free_audio_track<'a>(tracks: &'a [Track], clip: &Clip) -> Option<&'a Track> {
    tracks.iter().find(|track| {
        usable(track, TrackKind::Audio)
            && track.clips.iter().all(|existing| !overlaps(existing, clip))
    })
}

fn overlaps(existing: &Clip, clip: &Clip) -> bool {
    existing.start_us < clip.end_us() && existing.end_us() > clip.start_us
}
