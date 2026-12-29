use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildIdentity {
    pub version_code: i64,
    pub fingerprint: String,
}

impl BuildIdentity {
    pub fn matches(&self, profile: &BuildIdentity) -> bool {
        self.version_code == profile.version_code && self.fingerprint == profile.fingerprint
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchRequest {
    pub identity: BuildIdentity,
    pub profile: BuildIdentity,
}
