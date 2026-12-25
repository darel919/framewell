mod benchmark;
mod cache;
mod level;
mod pressure;

use benchmark::{MatchRequest, ProfileRequest, TriggerRequest};
use cache::{BudgetRequest, CleanupInput, IdleRequest, ReleaseRequest};
use pressure::{
    ConfidenceRequest, CpuShareRequest, GpuShareRequest, StepRequest, cpu_share, gpu_frame_share,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum Request {
    BenchmarkProfile(ProfileRequest),
    BenchmarkTrigger(TriggerRequest),
    ProfileMatches(MatchRequest),
    TimeToFailure(ConfidenceRequest),
    ResponseStep(StepRequest),
    CacheBudget(BudgetRequest),
    IdleCacheRelease(IdleRequest),
    CacheCleanup(CleanupInput),
    CacheRelease(ReleaseRequest),
    CpuShare(CpuShareRequest),
    GpuShare(GpuShareRequest),
}

pub fn call(request: Value) -> Result<Value, String> {
    let request: Request = serde_json::from_value(request).map_err(|e| e.to_string())?;
    Ok(match request {
        Request::BenchmarkProfile(request) => json!(benchmark::profile(request)),
        Request::BenchmarkTrigger(request) => json!(benchmark::should_run(request)),
        Request::ProfileMatches(request) => json!(request.identity.matches(&request.profile)),
        Request::TimeToFailure(request) => {
            json!(pressure::time_to_failure_confidence(&request.estimates))
        }
        Request::ResponseStep(request) => {
            json!(pressure::step_responses(request.state, request.level))
        }
        Request::CacheBudget(request) => {
            json!(cache::budget_bytes(
                request.total_ram_bytes,
                request.app_memory_limit_bytes
            ))
        }
        Request::IdleCacheRelease(request) => {
            json!(cache::should_release_idle(request.last_edit_age_ms))
        }
        Request::CacheCleanup(input) => json!(cache::plan_cleanup(input)),
        Request::CacheRelease(request) => json!(cache::retained_percent(&request)),
        Request::CpuShare(request) => json!(cpu_share(request)),
        Request::GpuShare(request) => json!(gpu_frame_share(request)),
    })
}
