pub mod generator;
pub mod route;
pub mod timeline;

#[cfg(test)]
mod route_tests;

use crate::model::{Clip, Generator, Media, Project, TrackKind, Us};
use crate::retime;
use serde::Deserialize;
use serde_json::{Value, json};
use timeline::selection::TrackList;
use timeline::{classify, segmenter, selection, source};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Request {
    GeneratorCacheName {
        generator: Generator,
        width: i32,
        height: i32,
    },
    Carries {
        track_kind: TrackKind,
        media: Box<Media>,
    },
    PlaysSound {
        clip: Box<Clip>,
        media: Option<Box<Media>>,
    },
    CanReverse {
        clip: Box<Clip>,
        media: Option<Box<Media>>,
    },
    PlaybackSpeed {
        clip: Box<Clip>,
    },
    SourceTime {
        clip: Box<Clip>,
        timeline_us: Us,
    },
    SpeedAt {
        clip: Box<Clip>,
        timeline_us: Us,
    },
    SpeedSteps {
        clip: Box<Clip>,
        start_us: Us,
        end_us: Us,
    },
    SourceSelection {
        media: Box<Media>,
        use_proxies: bool,
    },
    TrackList {
        project: Box<Project>,
        list: TrackList,
    },
    TrackStates {
        project: Box<Project>,
    },
    TrackSegments {
        project: Box<Project>,
        track_id: String,
        window_start_us: Us,
        window_end_us: Us,
    },
    ReferenceRouteSpans {
        project: Box<Project>,
    },
    ReferenceRouteProject {
        project: Box<Project>,
    },
}

pub fn call(request: Value) -> Result<Value, String> {
    let request: Request = serde_json::from_value(request).map_err(|e| e.to_string())?;
    Ok(match request {
        Request::GeneratorCacheName {
            generator,
            width,
            height,
        } => json!(generator::cache_name(&generator, width, height)),
        Request::Carries { track_kind, media } => json!(classify::carries(track_kind, &media)),
        Request::PlaysSound { clip, media } => {
            json!(selection::plays_sound(&clip, media.as_deref()))
        }
        Request::CanReverse { clip, media } => json!(retime::can_reverse(&clip, media.as_deref())),
        Request::PlaybackSpeed { clip } => json!(source::playback_speed(&clip)),
        Request::SourceTime { clip, timeline_us } => {
            json!(source::source_time(&clip, timeline_us))
        }
        Request::SpeedAt { clip, timeline_us } => {
            json!(retime::speed_at(&clip, timeline_us - clip.start_us))
        }
        Request::SpeedSteps {
            clip,
            start_us,
            end_us,
        } => json!(retime::speed_steps(&clip, start_us, end_us)),
        Request::SourceSelection { media, use_proxies } => {
            json!(source::source_choice(&media, use_proxies))
        }
        Request::TrackList { project, list } => json!(selection::track_list(&project, list)),
        Request::TrackStates { project } => json!(selection::track_states(&project)),
        Request::TrackSegments {
            project,
            track_id,
            window_start_us,
            window_end_us,
        } => json!(segmenter::track_segments(
            &project,
            &track_id,
            window_start_us,
            window_end_us,
        )?),
        Request::ReferenceRouteSpans { project } => json!(route::spans(&project)?),
        Request::ReferenceRouteProject { project } => {
            serde_json::to_value(route::bypassed(&project)).map_err(|e| e.to_string())?
        }
    })
}
