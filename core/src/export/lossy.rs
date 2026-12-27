use super::delivery::DeliveryTarget;
use crate::render::golden::lossy::{Budget, Route, Verdict, budget_for, judge};
use serde::Serialize;

pub const LOSSY_ACCURACY_DISCLOSURE: &str = "lossyAccuracyNotQualified";

const BUDGETS: &[(Route, Budget)] = &[];

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Qualification {
    verdict: &'static str,
    disclosure: Option<&'static str>,
}

pub fn qualify(target: &DeliveryTarget, bitrate: i64, device: &str) -> Qualification {
    let route = Route {
        codec: target.mime.clone(),
        profile: target.profile.to_string(),
        bitrate,
        device: device.to_owned(),
    };
    Qualification::of(&judge(None, budget_for(BUDGETS, &route)))
}

impl Qualification {
    fn of(verdict: &Verdict) -> Self {
        let (verdict, disclosure) = match verdict {
            Verdict::Pass => ("pass", None),
            Verdict::Fail(_) => ("exceeded", Some(LOSSY_ACCURACY_DISCLOSURE)),
            Verdict::Unqualified => ("unqualified", Some(LOSSY_ACCURACY_DISCLOSURE)),
            Verdict::Unmeasured => ("unmeasured", Some(LOSSY_ACCURACY_DISCLOSURE)),
        };
        Self {
            verdict,
            disclosure,
        }
    }
}
