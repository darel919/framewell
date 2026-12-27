use super::ledger::{Ledger, Substitution};
use super::schedule::{Missing, verify_schedule};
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

    pub fn observe(&mut self, frame: &Frame<'_>) -> Result<(), Vec<Missing>> {
        for obligation in &mut self.ledger.obligations {
            if obligation.clip_id == frame.clip_id
                && obligation.span.overlaps(frame.span)
                && frame.completed.contains(&obligation.stage.as_str())
            {
                obligation.completed = true;
            }
        }
        match verify_schedule(frame, self.intent) {
            Ok(()) => {
                self.ledger.supersede(frame.clip_id, frame.span);
                self.unavailable.remove(frame.clip_id);
                Ok(())
            }
            Err(missing) => {
                for gap in &missing {
                    let reason = gap_reason(gap);
                    self.fail(Report {
                        clip_id: gap.clip_id.as_str(),
                        backend: gap.backend,
                        span: gap.span,
                        stage: gap.stage,
                        cause: gap.cause,
                        reason: &reason,
                    });
                }
                Err(missing)
            }
        }
    }

    pub(super) fn finish_obligations(&mut self) {
        for obligation in std::mem::take(&mut self.ledger.obligations) {
            if !obligation.completed {
                self.fail(super::obligation::report(&obligation));
            }
        }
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
}

fn gap_reason(gap: &Missing) -> String {
    match gap.cause {
        Cause::NotScheduled => format!("{} was not scheduled", gap.stage),
        _ => format!("{} was scheduled but not drawn", gap.stage),
    }
}

pub fn missing_layer(
    session: &mut Session,
    backend: Backend,
    clip: &crate::model::Clip,
    time_us: crate::model::Us,
) {
    let intended = crate::render::gles::intended_stages(clip);
    let frame = Frame {
        clip_id: &clip.id,
        backend,
        span: Span {
            start_us: time_us,
            end_us: time_us.saturating_add(1),
        },
        user_disabled: false,
        intended: &intended,
        scheduled: &[],
        completed: &[],
    };
    let _ = session.observe(&frame);
}
