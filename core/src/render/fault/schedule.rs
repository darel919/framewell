use super::gap::stage_gaps;
use super::session::Frame;
use super::vocabulary::{Backend, Cause, Intent, Span};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Missing {
    pub clip_id: String,
    pub stage: &'static str,
    pub backend: Backend,
    pub span: Span,
    pub cause: Cause,
}

pub fn verify_schedule(frame: &Frame<'_>, intent: Intent) -> Result<(), Vec<Missing>> {
    if frame.user_disabled && intent != Intent::Export {
        return Ok(());
    }
    let missing: Vec<Missing> = stage_gaps(frame.intended, frame.scheduled, frame.completed)
        .into_iter()
        .map(|gap| Missing {
            clip_id: frame.clip_id.to_owned(),
            stage: gap.stage,
            backend: frame.backend,
            span: frame.span,
            cause: gap.cause,
        })
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(missing)
    }
}
