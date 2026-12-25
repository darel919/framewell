mod audio_integrity;
mod checkpoint;
mod chunks;
mod colour;
mod geometry;
mod identity;
mod issue;
mod naming;
mod outcome;
pub mod output_integrity;
mod plan;
mod progress;
mod range;
mod sources;
mod timeline;
mod timing;

use crate::model::{Project, Rate};
use checkpoint::FileRecord;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Request {
    SnapRange {
        range: range::ExportRange,
        rate: Rate,
        sequence_duration_us: i64,
    },
    PlanChunks {
        range: range::ExportRange,
        rate: Rate,
    },
    PendingChunks {
        spans: Vec<chunks::ChunkSpan>,
        checkpointed: Vec<usize>,
    },
    ChunkPlayhead {
        span: chunks::ChunkSpan,
        fraction: f32,
    },
    HeightLimit {
        source_width: i64,
        source_height: i64,
        short_edge: i64,
    },
    OutputSize {
        source_width: i64,
        source_height: i64,
        short_edge: i64,
        exact: bool,
        delivery_target: bool,
    },
    ScaledSize {
        source_width: i64,
        source_height: i64,
        height_limit: Option<i64>,
    },
    ExpectedFrames {
        duration_us: i64,
        rate: Rate,
    },
    FrameCountMatches {
        found: i64,
        expected: i64,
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
    ProgressEstimate {
        units: i64,
        completed: i64,
        unit_fraction: f32,
        active_millis: i64,
    },
    ProgressNotice {
        progress: f32,
        eta_seconds: Option<i64>,
        note: Option<String>,
        last_percent: Option<i64>,
    },
    TimeoutPauses {
        timed_out: bool,
        pipeline_finished: bool,
    },
    SettleOutcome {
        kind: outcome::Kind,
    },
    LaunchStep {
        crashed: bool,
        busy: bool,
        has_pending: bool,
    },
    CheckpointOpen {
        stored: Option<String>,
        key: String,
        sources: String,
    },
    CheckpointHas {
        manifest: String,
        chunk: Option<usize>,
        file: Option<FileRecord>,
    },
    CheckpointRecord {
        manifest: String,
        chunk: Option<usize>,
        file: Option<FileRecord>,
    },
}

pub fn call(request: Value) -> Result<Value, String> {
    let request: Request = serde_json::from_value(request).map_err(|e| e.to_string())?;
    Ok(match request {
        Request::SnapRange {
            range,
            rate,
            sequence_duration_us,
        } => json!(range.snapped_to(rate, sequence_duration_us)),
        Request::PlanChunks { range, rate } => json!(chunks::plan(range, rate)?),
        Request::PendingChunks {
            spans,
            checkpointed,
        } => json!(chunks::pending(spans, &checkpointed)),
        Request::ChunkPlayhead { span, fraction } => json!(span.playhead_at(fraction)),
        Request::HeightLimit {
            source_width,
            source_height,
            short_edge,
        } => json!(geometry::height_limit(
            size(source_width, source_height),
            short_edge
        )),
        Request::OutputSize {
            source_width,
            source_height,
            short_edge,
            exact,
            delivery_target,
        } => {
            let preset = geometry::Preset {
                short_edge,
                exact,
                delivery_target,
            };
            json!(geometry::output_size(
                size(source_width, source_height),
                preset
            ))
        }
        Request::ScaledSize {
            source_width,
            source_height,
            height_limit,
        } => json!(geometry::scaled_to_height(
            size(source_width, source_height),
            height_limit
        )),
        Request::ExpectedFrames { duration_us, rate } => {
            json!(timing::index_at_or_after(rate, duration_us))
        }
        Request::FrameCountMatches { found, expected } => {
            json!(output_integrity::frame_count_mismatch(found, expected).is_none())
        }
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
        Request::ProgressEstimate {
            units,
            completed,
            unit_fraction,
            active_millis,
        } => json!(progress::estimate(
            units,
            completed,
            unit_fraction,
            active_millis
        )),
        Request::ProgressNotice {
            progress,
            eta_seconds,
            note,
            last_percent,
        } => json!(progress::notice(
            progress,
            eta_seconds,
            note.as_deref(),
            last_percent
        )),
        Request::TimeoutPauses {
            timed_out,
            pipeline_finished,
        } => json!(outcome::timeout_pauses(timed_out, pipeline_finished)),
        Request::SettleOutcome { kind } => json!(outcome::settle(kind)),
        Request::LaunchStep {
            crashed,
            busy,
            has_pending,
        } => json!(outcome::launch_step(crashed, busy, has_pending)),
        Request::CheckpointOpen {
            stored,
            key,
            sources,
        } => json!(checkpoint::open(stored.as_deref(), &key, &sources)?),
        Request::CheckpointHas {
            manifest,
            chunk,
            file,
        } => json!(checkpoint::has(&manifest, chunk, file.as_ref())?),
        Request::CheckpointRecord {
            manifest,
            chunk,
            file,
        } => json!(checkpoint::record(&manifest, chunk, file)?),
    })
}

fn size(width: i64, height: i64) -> geometry::Size {
    geometry::Size { width, height }
}
