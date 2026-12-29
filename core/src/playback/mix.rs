use crate::model::{Clip, Us};
use crate::reference::timeline::source::playback_speed;
use serde::Serialize;

const MIN_DRIFT_US: Us = 40_000;
const MICROS_PER_SECOND: f64 = 1_000_000.0;
const DB_SCALE: f64 = 20.0;
const FOCUS_LOSS: i32 = -1;
const FOCUS_LOSS_TRANSIENT: i32 = -2;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct PlaybackRate {
    pub speed: f32,
    pub pitch: f32,
}

pub fn attenuation(clip_gain_db: f32, track_gain_db: f32) -> f32 {
    let decibels = clip_gain_db + track_gain_db;
    let gain = 10f64.powf(f64::from(decibels) / DB_SCALE) as f32;
    gain.min(1.0)
}

pub fn drift_tolerance_us(fps_num: u32, fps_den: u32) -> Us {
    let fps = fps_num as f32 / fps_den.max(1) as f32;
    ((MICROS_PER_SECOND / f64::from(fps)) as Us).max(MIN_DRIFT_US)
}

pub fn needs_realign(position_us: Us, master_us: Us, tolerance_us: Us) -> bool {
    (position_us - master_us).abs() > tolerance_us
}

pub fn playback_rate(clip: &Clip) -> PlaybackRate {
    let speed = playback_speed(clip);
    let pitch = if clip.preserve_pitch { 1.0 } else { speed };
    PlaybackRate { speed, pitch }
}

pub fn pauses_on_focus_change(change: i32) -> bool {
    matches!(change, FOCUS_LOSS | FOCUS_LOSS_TRANSIENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_lost_focus_pauses_playback() {
        assert!(pauses_on_focus_change(-1));
        assert!(pauses_on_focus_change(-2));
        assert!(!pauses_on_focus_change(-3));
        assert!(!pauses_on_focus_change(1));
    }
}
