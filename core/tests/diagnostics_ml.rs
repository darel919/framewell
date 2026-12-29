use framewell_core::diagnostics::call;
use serde_json::{Value, json};

const SEGMENT_BYTES: i64 = 10_485_760;
const DAY_MS: i64 = 24 * 60 * 60 * 1000;

fn ask(request: Value) -> Value {
    call(request).expect("the diagnostics request is well formed")
}

fn text(request: Value) -> String {
    ask(request)
        .as_str()
        .expect("the answer is a name or text")
        .to_owned()
}

fn exit_cause(reason: Option<i64>, uncaught: bool, clean: bool, api_level: i64) -> String {
    text(json!({
        "op": "classifyExit",
        "evidence": {
            "uncaughtMarker": uncaught,
            "reason": reason,
            "cleanShutdown": clean,
            "apiLevel": api_level,
        },
    }))
}

#[test]
fn system_reasons_map_to_their_causes() {
    assert_eq!(exit_cause(Some(4), false, false, 34), "JAVA_CRASH");
    assert_eq!(exit_cause(Some(5), false, false, 34), "NATIVE_CRASH");
    assert_eq!(exit_cause(Some(6), false, false, 34), "ANR");
    assert_eq!(exit_cause(Some(3), false, false, 34), "LOW_MEMORY");
    assert_eq!(exit_cause(Some(10), false, false, 34), "USER_STOPPED");
}

#[test]
fn force_stop_is_user_stopped_on_api_34_and_later_only() {
    assert_eq!(exit_cause(Some(11), false, false, 34), "USER_STOPPED");
    assert_eq!(exit_cause(Some(11), false, false, 33), "UNKNOWN");
}

#[test]
fn exits_without_a_crash_or_stop_reason_follow_the_session_marker() {
    assert_eq!(exit_cause(None, true, false, 34), "JAVA_CRASH");
    assert_eq!(exit_cause(None, false, true, 34), "CLEAN_SHUTDOWN");
    assert_eq!(exit_cause(Some(2), false, true, 34), "CLEAN_SHUTDOWN");
    assert_eq!(exit_cause(None, false, false, 34), "UNKNOWN");
    assert_eq!(exit_cause(Some(2), false, false, 34), "UNKNOWN");
}

#[test]
fn app_faults_are_crashes_and_anrs_only() {
    let fault = |cause: &str| ask(json!({ "op": "isAppFault", "cause": cause }));
    assert_eq!(fault("ANR"), json!(true));
    assert_eq!(fault("NATIVE_CRASH"), json!(true));
    assert_eq!(fault("LOW_MEMORY"), json!(false));
}

fn streak(cause: &str, earlier: Option<(&str, i64)>) -> i64 {
    let earlier =
        earlier.map(|(cause, exits)| json!({ "cause": cause, "consecutiveLowMemoryExits": exits }));
    ask(json!({ "op": "nextLowMemoryStreak", "cause": cause, "earlier": earlier }))
        .as_i64()
        .expect("streaks are integers")
}

fn reopens(cause: &str, exits: i64) -> bool {
    ask(json!({
        "op": "reopensAutomatically",
        "cause": cause,
        "consecutiveLowMemoryExits": exits,
    }))
    .as_bool()
    .expect("reopen decisions are flags")
}

#[test]
fn repeated_low_memory_exits_stop_the_automatic_reopen() {
    let first = streak("LOW_MEMORY", None);
    let second = streak("LOW_MEMORY", Some(("LOW_MEMORY", first)));
    assert!(reopens("LOW_MEMORY", first));
    assert!(!reopens("LOW_MEMORY", second));
}

#[test]
fn a_clean_exit_between_low_memory_kills_resets_the_streak() {
    let first = streak("LOW_MEMORY", None);
    let clean = streak("CLEAN_SHUTDOWN", Some(("LOW_MEMORY", first)));
    let later = streak("LOW_MEMORY", Some(("CLEAN_SHUTDOWN", clean)));
    assert!(reopens("CLEAN_SHUTDOWN", clean));
    assert!(reopens("LOW_MEMORY", later));
}

fn log_line(time: i64) -> String {
    json!({
        "time": time,
        "elapsed": 0,
        "session": "session",
        "level": "INFO",
        "thread": "main",
        "subsystem": "test",
        "message": "event",
    })
    .to_string()
}

fn line_fate(line: &str, cutoff_ms: i64) -> String {
    text(json!({ "op": "lineFate", "line": line, "cutoffMs": cutoff_ms }))
}

#[test]
fn records_before_the_cutoff_are_expired_and_torn_records_are_malformed() {
    assert_eq!(line_fate(&log_line(99), 100), "EXPIRED");
    assert_eq!(line_fate(&log_line(100), 100), "RETAINED");
    let line = log_line(500);
    assert_eq!(line_fate(&line[..line.len() - 1], 0), "MALFORMED");
}

#[test]
fn repair_rewrites_only_when_records_were_dropped_or_the_tail_was_torn() {
    let publishes = |dropped: i64, terminated: bool| {
        ask(json!({ "op": "repairPublishes", "dropped": dropped, "terminated": terminated }))
    };
    assert_eq!(publishes(0, true), json!(false));
    assert_eq!(publishes(1, true), json!(true));
    assert_eq!(publishes(0, false), json!(true));
}

#[test]
fn retention_is_seven_days_and_twenty_megabytes_of_logs() {
    let now = 1_000_000_000_000_i64;
    let cutoff = ask(json!({ "op": "retentionCutoff", "nowMs": now }));
    assert_eq!(cutoff, json!(now - 7 * DAY_MS));
    assert_eq!(
        ask(json!({ "op": "retentionPolicy" })),
        json!({ "retentionDays": 7, "maxLogBytes": 20_971_520 }),
    );
}

#[test]
fn segments_rotate_at_their_limit_and_expire_before_the_cutoff() {
    let rotates =
        |active: i64| ask(json!({ "op": "rotates", "activeBytes": active, "incomingBytes": 1 }));
    let expired = |modified: i64| {
        ask(json!({ "op": "segmentExpired", "modifiedMs": modified, "cutoffMs": 100 }))
    };
    assert_eq!(rotates(SEGMENT_BYTES), json!(true));
    assert_eq!(rotates(SEGMENT_BYTES - 1), json!(false));
    assert_eq!(expired(99), json!(true));
    assert_eq!(expired(100), json!(false));
}

fn skipped(route: &str, reason: &str) -> Value {
    json!({ "route": route, "outcome": "Skipped", "reason": reason })
}

fn loaded(route: &str) -> Value {
    json!({ "route": route, "outcome": "Loaded", "reason": "" })
}

fn route_step(attempts: Value) -> Value {
    ask(json!({ "op": "routeStep", "attempts": attempts }))
}

#[test]
fn selects_the_npu_first_and_falls_back_step_by_step() {
    assert_eq!(
        route_step(json!([])),
        json!({ "action": "Probe", "route": "Npu", "skipped": [] }),
    );
    assert_eq!(
        route_step(json!([loaded("Npu")])),
        json!({ "action": "Selected", "route": "Npu", "skipped": [] }),
    );
    assert_eq!(
        route_step(json!([skipped("Npu", "No NPU runtime")]))["route"],
        json!("Gpu"),
    );
    let attempts = json!([
        skipped("Npu", "No NPU runtime"),
        skipped("Gpu", "GPU delegate rejected model"),
        loaded("Cpu"),
    ]);
    assert_eq!(
        route_step(attempts),
        json!({
            "action": "Selected",
            "route": "Cpu",
            "skipped": [
                { "route": "Npu", "reason": "No NPU runtime" },
                { "route": "Gpu", "reason": "GPU delegate rejected model" },
            ],
        }),
    );
}

#[test]
fn reports_every_route_when_none_loads() {
    let attempts = json!([
        skipped("Npu", "No NPU runtime"),
        skipped("Gpu", "GPU delegate rejected model"),
        skipped("Cpu", "CPU runtime crashed"),
    ]);
    let step = route_step(attempts);
    assert_eq!(step["action"], json!("Failed"));
    assert_eq!(step["route"], json!(null));
    assert_eq!(step["skipped"].as_array().map(Vec::len), Some(3));
}

#[test]
fn attempts_out_of_route_order_are_rejected() {
    let out_of_order = json!({ "op": "routeStep", "attempts": [skipped("Gpu", "x")] });
    assert!(call(out_of_order).is_err());
}

#[test]
fn a_loadable_npu_bridge_is_allowed_and_a_missing_one_is_reported() {
    assert_eq!(
        ask(json!({ "op": "vendorLibrary" })),
        json!("framewell_npu")
    );
    let loaded =
        ask(json!({ "op": "vendorBridge", "error": null, "version": "HiAI_DDK_100.600.020.010" }));
    assert_eq!(loaded["allowed"], json!(true));
    assert_eq!(
        loaded["reason"],
        json!(
            "The NPU bridge framewell_npu loaded. Huawei runtime version: HiAI_DDK_100.600.020.010"
        ),
    );
    let missing =
        ask(json!({ "op": "vendorBridge", "error": "library not found", "version": null }));
    assert_eq!(missing["allowed"], json!(false));
    assert_eq!(
        missing["reason"],
        json!("The NPU bridge framewell_npu did not load: library not found")
    );
    let unresponsive = ask(json!({ "op": "vendorBridge", "error": null, "version": "" }));
    assert_eq!(unresponsive["allowed"], json!(false));
}

#[test]
fn only_a_kirin_soc_may_try_the_huawei_npu() {
    let kirin =
        ask(json!({ "op": "vendorSoc", "manufacturer": "HiSilicon", "model": "Kirin 9010" }));
    assert_eq!(kirin["allowed"], json!(true));
    assert_eq!(
        kirin["reason"],
        json!("Device SoC: HiSilicon Kirin 9010. The Huawei NPU route may be tried")
    );
    let other = ask(json!({ "op": "vendorSoc", "manufacturer": "Qualcomm", "model": "SM8550" }));
    assert_eq!(other["allowed"], json!(false));
    assert_eq!(
        other["reason"],
        json!(
            "Device SoC: Qualcomm SM8550. It is not a Kirin SoC, so the Huawei NPU route is not used"
        ),
    );
}

fn coverage(model: &str, npu: &[&str], gpu: &[&str], cpu: &[&str]) -> String {
    text(json!({
        "op": "operatorCoverage",
        "modelId": model,
        "npuOps": npu,
        "gpuOps": gpu,
        "cpuOps": cpu,
    }))
}

#[test]
fn formats_operator_counts_and_names_for_each_route() {
    assert_eq!(
        coverage(
            "mobilenet-v3",
            &["CONV_2D", "ADD"],
            &["SOFTMAX"],
            &["RESHAPE"]
        ),
        "Model: mobilenet-v3\nNPU (2): CONV_2D, ADD\nGPU (1): SOFTMAX\nCPU (1): RESHAPE",
    );
}

#[test]
fn shows_none_for_routes_without_operators() {
    assert_eq!(
        coverage("mobilenet-v3", &["CONV_2D"], &[], &[]),
        "Model: mobilenet-v3\nNPU (1): CONV_2D\nGPU (0): none\nCPU (0): none",
    );
}

fn busy(runs: Value, started_at_ms: i64, now_ms: i64) -> Value {
    ask(json!({
        "op": "timingBusy",
        "runs": runs,
        "startedAtMs": started_at_ms,
        "nowMs": now_ms,
    }))
}

#[test]
fn reports_the_busy_share_of_the_window() {
    let runs = json!([{ "startMs": 0, "endMs": 5000 }]);
    assert_eq!(busy(runs, 0, 10_000), json!(50.0));
}

#[test]
fn record_drops_runs_that_ended_before_the_window() {
    let first = ask(json!({
        "op": "timingRecord",
        "runs": [],
        "startMs": 0,
        "endMs": 5000,
    }));
    let runs = ask(json!({
        "op": "timingRecord",
        "runs": first,
        "startMs": 100_000,
        "endMs": 101_000,
    }));
    assert_eq!(runs, json!([{ "startMs": 100_000, "endMs": 101_000 }]));
    let share = busy(runs, 0, 101_000)
        .as_f64()
        .expect("the window has elapsed");
    assert!((share - 100.0 / 60.0).abs() < 1e-4);
}

#[test]
fn no_share_until_time_has_elapsed_since_start() {
    let runs = json!([{ "startMs": 5000, "endMs": 6000 }]);
    assert!(busy(runs, 5000, 5000).is_null());
}
