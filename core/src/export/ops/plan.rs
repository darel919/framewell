use crate::export::{identity, naming, plan, range, route, sources};
use crate::model::Project;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    RenderRoute(route::Request),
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
    },
    Admission {
        preset_available: bool,
        timeline: plan::Facts,
        audio_only: bool,
        range: range::ExportRange,
    },
    TimelineFacts {
        project: Box<Project>,
    },
    NeededMediaIds {
        project: Box<Project>,
    },
    NeededSources {
        project: Box<Project>,
    },
    MissingSources {
        project: Box<Project>,
        readable: Vec<String>,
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
        Request::ExportIdentity {
            snapshot_sha256,
            preset,
            audio_only,
            start_us,
            end_us,
        } => json!(identity::export_identity(
            &snapshot_sha256,
            &preset,
            audio_only,
            start_us,
            end_us
        )),
        Request::Admission {
            preset_available,
            timeline,
            audio_only,
            range,
        } => json!(plan::first_problem(
            preset_available,
            timeline,
            audio_only,
            range
        )),
        Request::TimelineFacts { project } => json!(plan::facts(&project)),
        Request::NeededMediaIds { project } => json!(sources::needed_media_ids(&project)),
        Request::NeededSources { project } => json!(sources::needed(&project)),
        Request::MissingSources { project, readable } => {
            json!(sources::missing(&project, &readable))
        }
        Request::GalleryFileName { project_name } => {
            json!(naming::gallery_file_name(&project_name))
        }
    })
}
