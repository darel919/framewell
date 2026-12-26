use super::identity::BuildIdentity;
use crate::device::level::Level;
use serde::Deserialize;

const MIN_BATTERY_PCT: f32 = 15.0;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TriggerRequest {
    pub profile: Option<BuildIdentity>,
    pub identity: BuildIdentity,
    pub exporting: bool,
    pub pressure: Level,
    pub battery: Battery,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Battery {
    pub capacity_pct: f32,
    pub charging: bool,
}

pub fn should_run(request: TriggerRequest) -> bool {
    let has_matching_profile = request
        .profile
        .as_ref()
        .is_some_and(|profile| request.identity.matches(profile));
    !has_matching_profile
        && !request.exporting
        && request.pressure == Level::Nominal
        && (request.battery.charging || request.battery.capacity_pct >= MIN_BATTERY_PCT)
}
