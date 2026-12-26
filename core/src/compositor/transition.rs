use crate::model::{Clip, TransitionKind, Us};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActiveTransition {
    pub kind: TransitionKind,
    pub progress: f32,
}

impl ActiveTransition {
    pub fn apply(self, color: [f32; 3], alpha: f32, coordinate_x: f32) -> ([f32; 3], f32) {
        let progress = self.progress.clamp(0.0, 1.0);
        match self.kind {
            TransitionKind::FadeFromBlack => (color.map(|channel| channel * progress), alpha),
            TransitionKind::CrossDissolve => (color, alpha * progress),
            TransitionKind::Wipe => (color, if coordinate_x <= progress { alpha } else { 0.0 }),
        }
    }
}

pub fn fade_gain(clip: &Clip, time_us: Us) -> f32 {
    progress_at(Some(clip.fade_in_us), time_us - clip.start_us)
        * progress_at(Some(clip.fade_out_us), clip.end_us() - time_us)
}

pub fn progress_at(duration_us: Option<Us>, clip_time_us: Us) -> f32 {
    match duration_us {
        Some(duration) if duration > 0 => (clip_time_us as f32 / duration as f32).clamp(0.0, 1.0),
        _ => 1.0,
    }
}
