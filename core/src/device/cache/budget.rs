use serde::Deserialize;

const MIB: i64 = 1024 * 1024;
const FIXED_BYTES: i64 = 512 * MIB;
const RAM_SHARE_DIVISOR: i64 = 8;
const APP_LIMIT_SHARE_DIVISOR: i64 = 4;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BudgetRequest {
    pub total_ram_bytes: i64,
    pub app_memory_limit_bytes: i64,
}

pub fn budget_bytes(total_ram_bytes: i64, app_memory_limit_bytes: i64) -> i64 {
    let ram_ceiling = total_ram_bytes / RAM_SHARE_DIVISOR;
    let app_limit_ceiling = app_memory_limit_bytes / APP_LIMIT_SHARE_DIVISOR;
    FIXED_BYTES.min(ram_ceiling).min(app_limit_ceiling).max(0)
}
