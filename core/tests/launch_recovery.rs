use framewell_core::diagnostics::call;
use serde_json::{Value, json};

fn ask(request: Value) -> Value {
    call(request).expect("the diagnostics request is well formed")
}

fn app_fault_streak(cause: &str, earlier: Option<i64>) -> i64 {
    let earlier = earlier.map(|count| json!({ "consecutiveAppFaults": count }));
    ask(json!({
        "op": "nextAppFaultStreak",
        "cause": cause,
        "openedProject": true,
        "earlier": earlier,
    }))
    .as_i64()
    .expect("streaks are integers")
}

fn reopens(low_memory_exits: i64, app_faults: i64) -> bool {
    ask(json!({
        "op": "reopensAutomatically",
        "consecutiveLowMemoryExits": low_memory_exits,
        "consecutiveAppFaults": app_faults,
    }))
    .as_bool()
    .expect("reopen decisions are flags")
}

#[test]
fn a_crash_or_hang_reopens_the_last_project_and_a_repeat_holds_it() {
    let first = app_fault_streak("JAVA_CRASH", None);
    assert!(reopens(0, first));

    let second = app_fault_streak("ANR", Some(first));
    assert_eq!(second, 2);
    assert!(!reopens(0, second));
}

#[test]
fn a_clean_session_between_faults_clears_the_hold() {
    let first = app_fault_streak("NATIVE_CRASH", None);
    let clean = app_fault_streak("CLEAN_SHUTDOWN", Some(first));
    assert_eq!(clean, 0);
    assert!(reopens(0, clean));

    let later = app_fault_streak("JAVA_CRASH", Some(clean));
    assert!(reopens(0, later));
}

#[test]
fn a_clean_session_without_a_project_keeps_the_fault_count() {
    let count = |opened: bool| {
        framewell_core::diagnostics::call(serde_json::json!({
            "op": "nextAppFaultStreak",
            "cause": "CLEAN_SHUTDOWN",
            "openedProject": opened,
            "earlier": { "consecutiveAppFaults": 2 },
        }))
        .expect("the streak request is well formed")
    };

    assert_eq!(count(false), 2);
    assert_eq!(count(true), 0);
}
