use super::obligation::Obligation;
use super::vocabulary::{Backend, Cause, Reason, Severity, Span};
use crate::model::Us;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Substitution {
    pub clip_id: String,
    pub stage: String,
    pub backend: Backend,
    pub start_us: Us,
    pub end_us: Us,
    pub severity: Severity,
    pub cause: Cause,
    pub reason: Reason,
}

impl Substitution {
    pub fn span(&self) -> Span {
        Span {
            start_us: self.start_us,
            end_us: self.end_us,
        }
    }

    fn same_fault(&self, other: &Self) -> bool {
        self.clip_id == other.clip_id
            && self.stage == other.stage
            && self.backend == other.backend
            && self.severity == other.severity
            && self.cause == other.cause
            && (self.reason == Reason::Unobserved) == (other.reason == Reason::Unobserved)
            && self.span().touches(other.span())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Ledger {
    substitutions: Vec<Substitution>,
    first_error: Option<Reason>,
    dropped: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) obligations: Vec<Obligation>,
}

impl Ledger {
    pub fn record(&mut self, substitution: Substitution) {
        if self.first_error.is_none() {
            self.first_error = Some(substitution.reason);
        }
        self.merge_or_push(substitution);
    }

    fn merge_or_push(&mut self, substitution: Substitution) {
        if let Some(known) = self
            .substitutions
            .iter_mut()
            .rev()
            .find(|known| known.same_fault(&substitution))
        {
            known.start_us = known.start_us.min(substitution.start_us);
            known.end_us = known.end_us.max(substitution.end_us);
        } else {
            self.substitutions.push(substitution);
        }
    }

    pub(super) fn clear_unobserved(&mut self, span: Span) {
        self.clear_span(span, |known| known.reason == Reason::Unobserved);
    }

    pub fn supersede(&mut self, clip_id: &str, span: Span) {
        self.clear_span(span, |known| {
            known.severity == Severity::Refused
                && known.clip_id == clip_id
                && known.reason != Reason::Unobserved
        });
    }

    fn clear_span(&mut self, span: Span, matches: impl Fn(&Substitution) -> bool) {
        let mut retained = Vec::with_capacity(self.substitutions.len());
        for mut known in self.substitutions.drain(..) {
            if !matches(&known) || !known.span().overlaps(span) {
                retained.push(known);
                continue;
            }
            if known.start_us < span.start_us {
                retained.push(Substitution {
                    end_us: span.start_us,
                    ..known.clone()
                });
            }
            if known.end_us > span.end_us {
                known.start_us = span.end_us;
                retained.push(known);
            }
        }
        self.substitutions = retained;
    }

    pub fn first_error(&self) -> Option<Reason> {
        self.first_error
    }

    pub fn substitutions(&self) -> &[Substitution] {
        &self.substitutions
    }

    pub fn dropped(&self) -> usize {
        self.dropped
    }

    pub fn refusals(&self) -> impl Iterator<Item = &Substitution> {
        self.substitutions
            .iter()
            .filter(|known| known.severity == Severity::Refused)
    }

    pub fn refusals_within(&self, span: Span) -> Vec<Substitution> {
        self.refusals()
            .filter(|known| known.span().overlaps(span))
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn substitution(start_us: i64, end_us: i64, reason: Reason) -> Substitution {
        Substitution {
            clip_id: "clip".into(),
            stage: "grade".into(),
            backend: Backend::Media3,
            start_us,
            end_us,
            severity: Severity::Substituted,
            cause: Cause::Failed,
            reason,
        }
    }

    #[test]
    fn contiguous_records_merge_and_the_first_error_is_kept() {
        let mut ledger = Ledger::default();
        ledger.record(substitution(0, 100, Reason::NotDrawn));
        ledger.record(substitution(100, 200, Reason::NotScheduled));
        assert_eq!(ledger.substitutions().len(), 1);
        assert_eq!(ledger.substitutions()[0].end_us, 200);
        assert_eq!(ledger.first_error(), Some(Reason::NotDrawn));
    }

    #[test]
    fn every_distinct_substitution_is_retained() {
        let mut ledger = Ledger::default();
        for index in 0..300 {
            let mut fault = substitution(0, 100, Reason::NotDrawn);
            fault.clip_id = format!("clip-{index}");
            ledger.record(fault);
        }
        assert_eq!(ledger.substitutions().len(), 300);
        assert_eq!(ledger.dropped(), 0);
    }
}
