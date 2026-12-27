use crate::model::{Clip, Us};
use crate::render::fault::{Backend, Cause, Frame, Reason, Report, Session, Span};
use crate::render::gles::intended_stages;

const HELD_FRAME_STAGE: &str = "heldFrame";

pub fn record_layer(session: &mut Session, clip: &Clip, time_us: Us, applied: &[&'static str]) {
    let intended = intended_stages(clip);
    let frame = Frame {
        clip_id: &clip.id,
        backend: Backend::Software,
        span: Span {
            start_us: time_us,
            end_us: time_us.saturating_add(1),
        },
        user_disabled: false,
        intended: &intended,
        scheduled: &intended,
        completed: applied,
    };
    session.observe(&frame).ok();
}

pub(super) fn held_frame_precision(session: &mut Session, clip: &Clip, time_us: Us) {
    session.fail(Report {
        clip_id: &clip.id,
        backend: Backend::Software,
        span: Span {
            start_us: time_us,
            end_us: time_us.saturating_add(1),
        },
        stage: HELD_FRAME_STAGE,
        cause: Cause::Precision,
        reason: Reason::HeldHdrFrame,
    });
}

pub(super) fn missing_matte(session: &mut Session, clip: &Clip, time_us: Us, reason: Reason) {
    session.fail(Report {
        clip_id: &clip.id,
        backend: Backend::Software,
        span: Span {
            start_us: time_us,
            end_us: time_us.saturating_add(1),
        },
        stage: crate::matting::STAGE,
        cause: Cause::MissingInput,
        reason,
    });
}
