mod exit;
mod log_pruning;
mod ml;
#[cfg(target_os = "android")]
pub(crate) use ml::agreement::outputs_agree;
mod redact;
pub mod resources;
mod retention;

use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Request {
    ResourceReport,
    Redact {
        text: String,
    },
    RedactReport {
        text: String,
    },
    RetentionPolicy,
    RetentionCutoff {
        now_ms: i64,
    },
    SegmentExpired(retention::SegmentAge),
    Rotates(retention::SegmentWrite),
    LineFate(log_pruning::Line),
    RepairPublishes(log_pruning::Repair),
    ClassifyExit {
        evidence: exit::Evidence,
    },
    IsAppFault {
        cause: exit::ExitCause,
    },
    NextLowMemoryStreak(exit::Streak),
    NextAppFaultStreak(exit::AppFaultStreak),
    ReopensAutomatically(exit::Reopen),
    RouteStep {
        attempts: Vec<ml::route::Attempt>,
    },
    VendorLibrary,
    VendorSoc {
        manufacturer: Option<String>,
        model: Option<String>,
    },
    VendorBridge {
        error: Option<String>,
        version: Option<String>,
    },
    OperatorCoverage(ml::coverage::OperatorCoverage),
    TimingRecord(ml::timing::Record),
    TimingBusy(ml::timing::Busy),
}

pub fn call(request: Value) -> Result<Value, String> {
    let request: Request = serde_json::from_value(request).map_err(|e| e.to_string())?;
    Ok(match request {
        Request::ResourceReport => resources::report(),
        Request::Redact { text } => json!(redact::redact(&text)),
        Request::RedactReport { text } => json!(redact::redact_report(&text)),
        Request::RetentionPolicy => json!(retention::policy()),
        Request::RetentionCutoff { now_ms } => json!(retention::cutoff_for(now_ms)),
        Request::SegmentExpired(age) => json!(age.expired()),
        Request::Rotates(write) => json!(write.rotates()),
        Request::LineFate(line) => json!(line.fate()),
        Request::RepairPublishes(repair) => json!(repair.publishes()),
        Request::ClassifyExit { evidence } => json!(exit::classify(&evidence)),
        Request::IsAppFault { cause } => json!(exit::is_app_fault(cause)),
        Request::NextLowMemoryStreak(streak) => json!(streak.next_count()),
        Request::NextAppFaultStreak(streak) => json!(streak.next_count()),
        Request::ReopensAutomatically(reopen) => json!(reopen.reopens()),
        Request::RouteStep { attempts } => json!(ml::route::next_step(&attempts)?),
        Request::VendorLibrary => json!(ml::vendor::LIBRARY),
        Request::VendorSoc {
            manufacturer,
            model,
        } => json!(ml::vendor::soc_gate(&ml::vendor::Soc {
            manufacturer,
            model,
        })),
        Request::VendorBridge { error, version } => json!(ml::vendor::bridge_gate(
            error.as_deref(),
            version.as_deref(),
        )),
        Request::OperatorCoverage(coverage) => json!(coverage.format()),
        Request::TimingRecord(record) => json!(record.apply()),
        Request::TimingBusy(busy) => json!(busy.percent()),
    })
}
