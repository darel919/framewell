use crate::model::{Clip, Us};
use crate::render::fault::{Backend, Frame, Session, Span};
use crate::render::gles::intended_stages;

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
