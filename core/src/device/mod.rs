mod benchmark;
mod cache;
mod level;
mod pressure;

use benchmark::{MatchRequest, ProfileRequest, TriggerRequest};
use cache::{CleanupInput, ReleaseRequest};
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
            let state = pressure::step_responses(request.state, request.level);
            json!({
                "active": state.active,
                "calmRuns": state.calm_runs,
                "work": state.work(),
            })
        }
        Request::CacheCleanup(input) => json!(cache::plan_cleanup(input)),
        Request::CacheRelease(request) => json!(cache::retained_percent(&request)),
        Request::CpuShare(request) => json!(cpu_share(request)),
        Request::GpuShare(request) => json!(gpu_frame_share(request)),
    })
}
