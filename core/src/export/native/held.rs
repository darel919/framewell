use crate::export::issue::{Hold, Issue};
use crate::export::range::ExportRange;
use crate::export::route::RouteProblem;
use crate::render::fault::Hold as RefusalHold;
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Held {
    code: &'static str,
    hold: Hold,
    #[serde(skip_serializing_if = "Option::is_none")]
    issue: Option<Issue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    diagnostic: Option<String>,
}

impl Held {
    pub fn route(problem: RouteProblem, range: ExportRange, diagnostic: Option<String>) -> Self {
        Self {
            code: problem.code(),
            hold: problem.hold(Some(range)),
            issue: None,
            diagnostic,
        }
    }

    pub fn checkpoint(refusal: RefusalHold, range: ExportRange) -> Option<Self> {
        let issue = Issue::required_stage(refusal.refusals.into_iter().next()?);
        let hold = issue.hold(Some(range), None);
        Some(Self {
            code: "requiredStage",
            hold,
            issue: Some(issue),
            diagnostic: None,
        })
    }
}
