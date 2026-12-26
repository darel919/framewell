use super::gap::{StageGap, stage_gaps};
use super::ledger::{Ledger, Substitution};
use super::vocabulary::{Backend, Cause, GradeStatus, Intent, Span};
use std::collections::BTreeSet;

pub struct Frame<'a> {
    pub clip_id: &'a str,
    pub backend: Backend,
    pub span: Span,
    pub user_disabled: bool,
    pub intended: &'a [&'static str],
    pub scheduled: &'a [&'a str],
    pub completed: &'a [&'a str],
}

#[derive(Debug, Clone, Copy)]
pub struct Report<'a> {
    pub clip_id: &'a str,
    pub backend: Backend,
    pub span: Span,
    pub stage: &'a str,
    pub cause: Cause,
    pub reason: &'a str,
}

pub struct Session {
    intent: Intent,
    ledger: Ledger,
    unavailable: BTreeSet<String>,
}

impl Session {
    pub fn new(intent: Intent) -> Self {
        Self::resume(intent, Ledger::default())
    }

    pub fn resume(intent: Intent, ledger: Ledger) -> Self {
        Self {
            intent,
            ledger,
            unavailable: BTreeSet::new(),
        }
    }

    pub fn intent(&self) -> Intent {
        self.intent
    }

    pub fn ledger(&self) -> &Ledger {
        &self.ledger
    }

    pub fn observe(&mut self, frame: &Frame<'_>) -> Result<(), Vec<StageGap>> {
        let gaps = self.gaps_of(frame);
        if gaps.is_empty() {
            self.ledger.supersede(frame.clip_id, frame.span);
            self.unavailable.remove(frame.clip_id);
            return Ok(());
        }
        for gap in &gaps {
            let reason = gap_reason(gap);
            self.fail(Report {
                clip_id: frame.clip_id,
                backend: frame.backend,
                span: frame.span,
                stage: gap.stage,
                cause: gap.cause,
                reason: &reason,
            });
        }
        Err(gaps)
    }

    pub fn fail(&mut self, report: Report<'_>) {
        self.ledger.record(Substitution {
            clip_id: report.clip_id.to_owned(),
            stage: report.stage.to_owned(),
            backend: report.backend,
            start_us: report.span.start_us,
            end_us: report.span.end_us,
            severity: self.intent.severity(),
            cause: report.cause,
            reason: report.reason.to_owned(),
        });
        self.unavailable.insert(report.clip_id.to_owned());
    }

    pub fn grade_status(&self, clip_id: &str) -> GradeStatus {
        if self.unavailable.contains(clip_id) {
            GradeStatus::Unavailable
        } else {
            GradeStatus::Current
        }
    }

    fn gaps_of(&self, frame: &Frame<'_>) -> Vec<StageGap> {
        if frame.user_disabled && self.intent != Intent::Export {
            return Vec::new();
        }
        stage_gaps(frame.intended, frame.scheduled, frame.completed)
    }
}

fn gap_reason(gap: &StageGap) -> String {
    match gap.cause {
        Cause::NotScheduled => format!("{} was not scheduled", gap.stage),
        _ => format!("{} was scheduled but not drawn", gap.stage),
    }
}
