use crate::export::delivery::DeliveryTarget;
use crate::export::segments::{self, SegmentFormat};
use crate::export::{identity, naming, originals, plan, range, route, sources};
use crate::model::Project;
use crate::render::fault::{Ledger, Span};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::PathBuf;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    RenderRoute(route::Request),
    DeliveryFaults {
        ledger: Ledger,
        range: Option<Span>,
    },
    LoadSnapshot {
        path: PathBuf,
    },
    SegmentFormats {
        segments: Vec<SegmentFormat>,
        target: Option<DeliveryTarget>,
    },
    VideoDepth {
        mime: String,
        profile: Option<i32>,
        config: Vec<u8>,
    },
    ExportIdentity {
        snapshot_sha256: String,
        preset: identity::Preset,
        audio_only: bool,
        start_us: i64,
        end_us: Option<i64>,
        sequence_id: Option<String>,
        #[serde(default)]
        hdr_override: Option<String>,
    },
    Admission {
        preset_available: bool,
        timeline: plan::Facts,
        audio_only: bool,
        range: range::ExportRange,
        target: Option<DeliveryTarget>,
    },
    TimelineFacts {
        project: Box<Project>,
    },
    NeededMediaIds {
        project: Box<Project>,
    },
    NeededSources {
        project: Box<Project>,
        range: Option<range::ExportRange>,
        #[serde(default)]
        audio_only: bool,
    },
    MissingSources {
        project: Box<Project>,
        readable: Vec<String>,
        range: Option<range::ExportRange>,
        #[serde(default)]
        audio_only: bool,
    },
    OriginalsOnly {
        project: Box<Project>,
    },
    GalleryFileName {
        project_name: String,
    },
}

pub fn call(request: Request) -> Result<Value, String> {
    Ok(match request {
        Request::VideoDepth {
            mime,
            profile,
            config,
        } => {
            json!(crate::media::source::depth::probe(&mime, profile, &config))
        }
        Request::RenderRoute(request) => json!(route::route(request)?),
        Request::SegmentFormats { segments, target } => {
            json!(segments::segments_issue(&segments, target.as_ref()).map(segments::hold))
        }
        Request::DeliveryFaults { ledger, range } => match range {
            Some(span) => json!(ledger.refusals_within(span)),
            None => json!(ledger.refusals().collect::<Vec<_>>()),
        },
        Request::LoadSnapshot { path } => {
            json!(crate::store::load_snapshot(&path).map_err(|error| error.to_string())?)
        }
        Request::ExportIdentity {
            snapshot_sha256,
            preset,
            audio_only,
            start_us,
            end_us,
            sequence_id,
            hdr_override,
        } => json!(identity::export_identity(
            &snapshot_sha256,
            &preset,
            audio_only,
            start_us,
            end_us,
            sequence_id.as_deref(),
            hdr_override.as_deref()
        )),
        Request::Admission {
            preset_available,
            timeline,
            audio_only,
            range,
            target,
        } => json!(plan::first_problem(
            preset_available,
            timeline,
            audio_only,
            range,
            target.as_ref()
        )),
        Request::TimelineFacts { project } => json!(plan::facts(&project)),
        Request::NeededMediaIds { project } => json!(sources::needed_media_ids(&project)),
        Request::NeededSources {
            project,
            range,
            audio_only,
        } => json!(sources::needed(&project, range, audio_only)),
        Request::MissingSources {
            project,
            readable,
            range,
            audio_only,
        } => {
            json!(sources::missing(&project, &readable, range, audio_only))
        }
        Request::OriginalsOnly { mut project } => {
            originals::original_only(&mut project);
            json!(project)
        }
        Request::GalleryFileName { project_name } => {
            json!(naming::gallery_file_name(&project_name))
        }
    })
}
