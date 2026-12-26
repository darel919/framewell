use crate::export::{chunks, range, timing};
use crate::model::Rate;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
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
    ExpectedFrames {
        duration_us: i64,
        rate: Rate,
    },
}

pub fn call(request: Request) -> Result<Value, String> {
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
        Request::ExpectedFrames { duration_us, rate } => {
            json!(timing::index_at_or_after(rate, duration_us))
        }
    })
}
