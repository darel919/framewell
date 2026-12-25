use crate::model::Us;
use serde::Serialize;

pub const RATE_HZ: u32 = 16_000;
pub const WINDOW_MS: u32 = 10;
pub const SILENCE_DB: f32 = -120.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Window {
    pub rate_hz: u32,
    pub window_ms: u32,
    pub window_us: Us,
    pub frames: usize,
}

pub fn window() -> Window {
    Window {
        rate_hz: RATE_HZ,
        window_ms: WINDOW_MS,
        window_us: Us::from(WINDOW_MS) * 1_000,
        frames: (RATE_HZ * WINDOW_MS / 1_000) as usize,
    }
}
