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
        #[serde(default)]
        native: bool,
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
        #[serde(default)]
        start_offset_us: i64,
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
        Request::PlanChunks {
            range,
            rate,
            native,
        } => json!(if native {
            chunks::plan_native(range, rate)?
        } else {
            chunks::plan(range, rate)?
        }),
        Request::PendingChunks {
            spans,
            checkpointed,
        } => json!(chunks::pending(spans, &checkpointed)),
        Request::ChunkPlayhead { span, fraction } => json!(span.playhead_at(fraction)),
        Request::ExpectedFrames {
            duration_us,
            start_offset_us,
            rate,
        } => {
            json!(
                timing::index_at_or_after(rate, start_offset_us.saturating_add(duration_us))
                    - timing::index_at_or_after(rate, start_offset_us)
            )
        }
    })
}
