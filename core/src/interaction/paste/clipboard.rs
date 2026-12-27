use crate::model::{Clip, GradeDomain};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Clipboard {
    pub clip: Clip,
    #[serde(default)]
    pub legacy_grade_domain: bool,
}

impl Clipboard {
    pub fn grade_domain(&self) -> GradeDomain {
        self.clip
            .grade_domain
            .unwrap_or(if self.legacy_grade_domain {
                GradeDomain::Legacy
            } else {
                GradeDomain::Managed
            })
    }
}
