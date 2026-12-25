mod audio_integrity;
mod chunks;
mod colour;
mod geometry;
mod issue;
pub mod output_integrity;
mod range;
mod timeline;
mod timing;

use crate::model::Rate;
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
    })
}

fn size(width: i64, height: i64) -> geometry::Size {
    geometry::Size { width, height }
}
