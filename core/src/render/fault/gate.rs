use super::ledger::{Ledger, Substitution};
use super::session::Session;
use super::vocabulary::Span;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hold {
    pub refusals: Vec<Substitution>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RetryReason {
    ExportHeld,
}

impl RetryReason {
    pub fn code(self) -> &'static str {
        match self {
            Self::ExportHeld => "exportHeld",
        }
    }
}

impl Hold {
    pub fn retry_reason(&self) -> RetryReason {
        RetryReason::ExportHeld
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HoldRequest {
    ledger: Ledger,
    span: Option<Span>,
}

pub fn hold(request: HoldRequest) -> Option<Hold> {
    let refusals = match request.span {
        Some(span) => request.ledger.refusals_within(span),
        None => request.ledger.refusals().cloned().collect(),
    };
    (!refusals.is_empty()).then_some(Hold { refusals })
}

pub fn checkpoint<T>(session: &Session, span: Span, write: impl FnOnce() -> T) -> Result<T, Hold> {
    gated(session.ledger().refusals_within(span), write)
}

pub fn publish<T>(session: &Session, write: impl FnOnce() -> T) -> Result<T, Hold> {
    let refusals = session.ledger().refusals().cloned().collect();
    gated(refusals, write)
}

fn gated<T>(refusals: Vec<Substitution>, write: impl FnOnce() -> T) -> Result<T, Hold> {
    if refusals.is_empty() {
        Ok(write())
    } else {
        Err(Hold { refusals })
    }
}
