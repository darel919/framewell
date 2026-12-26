use crate::export::{outcome, output_integrity, progress};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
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
    InspectDeliveryFile {
        path: std::path::PathBuf,
    },
    FrameCountMatches {
        found: i64,
        expected: i64,
    },
}

pub fn call(request: Request) -> Result<Value, String> {
    Ok(match request {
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
        Request::InspectDeliveryFile { path } => json!(crate::export::mp4::inspect(&path)),
        Request::FrameCountMatches { found, expected } => {
            json!(output_integrity::frame_count_mismatch(found, expected).is_none())
        }
    })
}
