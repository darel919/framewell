use serde::Deserialize;

const IDLE_RELEASE_AFTER_MS: i64 = 60_000;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IdleRequest {
    pub last_edit_age_ms: i64,
}

pub fn should_release_idle(last_edit_age_ms: i64) -> bool {
    last_edit_age_ms >= IDLE_RELEASE_AFTER_MS
}
