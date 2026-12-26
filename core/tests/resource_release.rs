use framewell_core::device::call;
use serde_json::{Value, json};

const RUNNING_MODERATE_TRIM: i64 = 5;
const RUNNING_LOW_TRIM: i64 = 10;
const RUNNING_CRITICAL_TRIM: i64 = 15;
const UI_HIDDEN_TRIM: i64 = 20;

fn retained(request: Value) -> i64 {
    call(request)
        .expect("release request succeeds")
        .as_i64()
        .expect("retained percent is a whole number")
}

fn memory_trim(trim_level: i64) -> i64 {
    retained(json!({
        "op": "cacheRelease",
        "event": "MEMORY_TRIM",
        "trimLevel": trim_level,
    }))
}

#[test]
fn closing_a_project_or_leaving_the_foreground_releases_every_ram_cache_entry() {
    assert_eq!(
        retained(json!({ "op": "cacheRelease", "event": "PROJECT_CLOSED" })),
        0
    );
    assert_eq!(
        retained(json!({ "op": "cacheRelease", "event": "BACKGROUNDED" })),
        0
    );
}

#[test]
fn light_memory_pressure_keeps_half_and_critical_or_background_trims_release_everything() {
    assert_eq!(memory_trim(RUNNING_MODERATE_TRIM), 50);
    assert_eq!(memory_trim(RUNNING_LOW_TRIM), 50);
    assert_eq!(memory_trim(RUNNING_CRITICAL_TRIM), 0);
    assert_eq!(memory_trim(UI_HIDDEN_TRIM), 0);
}
