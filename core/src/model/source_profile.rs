use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SourceProfile {
    #[default]
    Auto,
    Rec709,
    AppleLog2,
    Hlg,
    Pq,
    Unknown,
}

impl SourceProfile {
    pub fn is_auto(&self) -> bool {
        matches!(self, Self::Auto)
    }
}
