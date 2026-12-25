use framewell_core::device::call;
use serde_json::{Value, json};

const MIB: i64 = 1024 * 1024;
const GIB: i64 = 1024 * MIB;
const DAY_MS: i64 = 24 * 60 * 60 * 1000;
const NOW_MS: i64 = 100 * DAY_MS;

fn run(request: Value) -> Value {
    call(request).expect("device request succeeds")
}

fn identity(version_code: i64, fingerprint: &str) -> Value {
    json!({ "versionCode": version_code, "fingerprint": fingerprint })
}

fn battery_reading(capacity_pct: f32, charging: bool) -> Value {
    json!({ "capacityPct": capacity_pct, "charging": charging, "drainPctPerHour": 5.0 })
}

fn should_benchmark(profile: Value, exporting: bool, pressure: &str, battery: Value) -> bool {
    run(json!({
        "op": "benchmarkTrigger",
        "profile": profile,
        "identity": identity(7, "os-1"),
        "exporting": exporting,
        "pressure": pressure,
        "battery": battery,
    }))
    .as_bool()
    .expect("trigger returns a bool")
}

#[test]
fn first_launch_measures_and_a_matching_profile_is_reused() {
    assert!(should_benchmark(
        Value::Null,
        false,
        "Nominal",
        battery_reading(80.0, false)
    ));
    assert!(!should_benchmark(
        identity(7, "os-1"),
        false,
        "Nominal",
        battery_reading(80.0, false)
    ));
}

#[test]
fn profile_from_another_app_build_or_os_is_measured_again() {
    assert!(should_benchmark(
        identity(6, "os-1"),
        false,
        "Nominal",
        battery_reading(80.0, false)
    ));
    assert!(should_benchmark(
        identity(7, "os-0"),
        false,
        "Nominal",
        battery_reading(80.0, false)
    ));
}

#[test]
fn export_or_any_pressure_defers_the_benchmark() {
    let charged = || battery_reading(80.0, false);
    assert!(!should_benchmark(Value::Null, true, "Nominal", charged()));
    assert!(!should_benchmark(Value::Null, false, "Warn", charged()));
    assert!(!should_benchmark(Value::Null, false, "Pause", charged()));
}

#[test]
fn low_unplugged_battery_defers_the_benchmark_but_charging_does_not() {
    assert!(!should_benchmark(
        Value::Null,
        false,
        "Nominal",
        battery_reading(14.0, false)
    ));
    assert!(should_benchmark(
        Value::Null,
        false,
        "Nominal",
        battery_reading(14.0, true)
    ));
}

fn profile(measurements: Value) -> Value {
    run(json!({
        "op": "benchmarkProfile",
        "identity": identity(7, "os-1"),
        "measurements": measurements,
    }))
}

fn audio_tracks(cost_per_track: Value) -> Value {
    profile(json!({
        "codec": { "maxInstances": 1, "supports4k": false },
        "h264": null,
        "fillRateMpxPerSec": null,
        "storageMbPerSec": 1.0,
        "recordingLatencyUs": 0,
        "audioMixCostPerTrack": cost_per_track,
    }))["maxAudioTracks"]
        .clone()
}

#[test]
fn audio_budget_is_capped_by_mix_cost_and_keeps_one_track_when_unmeasured_or_costly() {
    assert_eq!(audio_tracks(json!(0.001)), json!(8));
    assert_eq!(audio_tracks(json!(0.125)), json!(2));
    assert_eq!(audio_tracks(Value::Null), json!(1));
    assert_eq!(audio_tracks(json!(1.0)), json!(1));
}

#[test]
fn profile_picks_the_largest_preview_that_decode_and_fill_rate_sustain() {
    let result = profile(json!({
        "codec": { "maxInstances": 4, "supports4k": true },
        "h264": { "encodeFps": 60.0, "decodeFps": 120.0 },
        "fillRateMpxPerSec": 500.0,
        "storageMbPerSec": 300.0,
        "recordingLatencyUs": 20000,
        "audioMixCostPerTrack": 0.001,
    }));
    assert_eq!(result["maxPreviewHeight"], json!(720));
    assert_eq!(result["proxyHeight"], json!(720));
    assert_eq!(result["maxVideoTracks"], json!(3));
    assert_eq!(result["maxAudioTracks"], json!(8));
    assert_eq!(result["h264DecodeFps"], json!(120.0));
}

#[test]
fn unmeasured_device_falls_back_to_the_lowest_preview_and_one_track() {
    let result = profile(json!({
        "codec": { "maxInstances": 1, "supports4k": false },
        "h264": null,
        "fillRateMpxPerSec": null,
        "storageMbPerSec": 1.0,
        "recordingLatencyUs": 0,
        "audioMixCostPerTrack": null,
    }));
    assert_eq!(result["maxPreviewHeight"], json!(540));
    assert_eq!(result["proxyHeight"], json!(540));
    assert_eq!(result["maxVideoTracks"], json!(1));
    assert_eq!(result["maxAudioTracks"], json!(1));
}

fn confidence(estimates: Value) -> Value {
    run(json!({ "op": "timeToFailure", "estimates": estimates }))
}

#[test]
fn steady_estimates_are_high_confidence_and_one_fresh_estimate_is_low() {
    assert_eq!(confidence(json!([40.0, 41.0, 39.5])), json!("High"));
    assert_eq!(confidence(json!([null, 12.0])), json!("Low"));
}

fn budget(total_ram_bytes: i64, app_memory_limit_bytes: i64) -> i64 {
    run(json!({
        "op": "cacheBudget",
        "totalRamBytes": total_ram_bytes,
        "appMemoryLimitBytes": app_memory_limit_bytes,
    }))
    .as_i64()
    .expect("budget is an integer")
}

#[test]
fn budget_is_the_fixed_cap_when_memory_allows_and_scales_down_under_the_app_limit() {
    assert_eq!(budget(12 * GIB, 2 * GIB), 512 * MIB);
    assert_eq!(budget(12 * GIB, 512 * MIB), 128 * MIB);
    assert_eq!(budget(2 * GIB, 4 * GIB), 256 * MIB);
}

#[test]
fn unknown_memory_figures_give_no_cache() {
    assert_eq!(budget(0, 4 * GIB), 0);
    assert_eq!(budget(-1, 4 * GIB), 0);
}

#[test]
fn cache_is_released_only_once_the_last_edit_is_sixty_seconds_old() {
    let released = |last_edit_age_ms: i64| {
        run(json!({ "op": "idleCacheRelease", "lastEditAgeMs": last_edit_age_ms }))
            .as_bool()
            .expect("release decision is a bool")
    };
    assert!(!released(0));
    assert!(!released(59_999));
    assert!(released(60_000));
    assert!(released(600_000));
}

fn step(state: Value, level: &str) -> Value {
    run(json!({ "op": "responseStep", "state": state, "level": level }))
}

#[test]
fn each_response_engages_at_its_level_and_reverses_only_after_three_calm_samples() {
    let levels = [
        "Nominal", "Warn", "Reduce", "Pause", "Reduce", "Reduce", "Reduce", "Warn", "Warn", "Warn",
        "Nominal", "Nominal", "Nominal",
    ];
    let none = json!([]);
    let warned = json!(["SlowBackgroundWork"]);
    let reduced = json!(["SlowBackgroundWork", "LowerPreviewStep", "PauseMlJobs"]);
    let all = json!([
        "SlowBackgroundWork",
        "LowerPreviewStep",
        "PauseMlJobs",
        "PauseExportAtCheckpoint",
    ]);
    let expected = [
        &none, &warned, &reduced, &all, &all, &all, &reduced, &reduced, &reduced, &warned, &warned,
        &warned, &none,
    ];
    let mut state = json!({ "active": [], "calmRuns": {} });
    for (level, expected) in levels.into_iter().zip(expected) {
        state = step(state, level);
        assert_eq!(state["active"], *expected);
    }
}

#[test]
fn flapping_around_a_threshold_never_reverses_an_action() {
    let reduced = json!(["SlowBackgroundWork", "LowerPreviewStep", "PauseMlJobs"]);
    let mut state = json!({ "active": [], "calmRuns": {} });
    for level in [
        "Reduce", "Nominal", "Reduce", "Nominal", "Reduce", "Nominal",
    ] {
        state = step(state, level);
        assert_eq!(state["active"], reduced);
    }
}

fn entry(media_id: &str, bytes: i64, last_modified_ms: i64) -> Value {
    json!({ "mediaId": media_id, "bytes": bytes, "lastModifiedMs": last_modified_ms })
}

fn cleanup(usages: Value, regenerable: Value, proxies: Value, cache_limit_bytes: i64) -> Value {
    run(json!({
        "op": "cacheCleanup",
        "unusedDays": 7,
        "nowMs": NOW_MS,
        "cacheLimitBytes": cache_limit_bytes,
        "usages": usages,
        "regenerable": regenerable,
        "proxies": proxies,
    }))
}

#[test]
fn expired_media_is_deleted_then_least_recent_entries_go_until_under_budget() {
    let usages = json!([
        { "lastUsedMs": NOW_MS, "mediaIds": ["live"] },
        { "lastUsedMs": NOW_MS - 30 * DAY_MS, "mediaIds": ["stale"] },
    ]);
    let regenerable = json!([
        entry("live", 10, 1),
        entry("stale", 20, 2),
        entry("other", 30, 3)
    ]);
    let proxies = json!([entry("live", 100, 5), entry("other", 200, 6)]);
    let plan = cleanup(usages, regenerable, proxies, 150);
    assert_eq!(plan["deleteRegenerable"], json!([1, 0, 2]));
    assert_eq!(
        plan["proxyCandidates"],
        json!([{ "mediaId": "live", "bytes": 100 }, { "mediaId": "other", "bytes": 200 }])
    );
    assert_eq!(plan["unreadableProjects"], json!(0));
}

#[test]
fn an_unreadable_project_blocks_expiry_deletion_but_is_still_reported() {
    let usages = json!([
        { "lastUsedMs": NOW_MS - 30 * DAY_MS, "mediaIds": ["stale"] },
        { "lastUsedMs": NOW_MS, "mediaIds": null },
    ]);
    let plan = cleanup(usages, json!([entry("stale", 20, 2)]), json!([]), GIB);
    assert_eq!(plan["deleteRegenerable"], json!([]));
    assert_eq!(plan["proxyCandidates"], json!([]));
    assert_eq!(plan["unreadableProjects"], json!(1));
}
