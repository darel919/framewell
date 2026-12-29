use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

pub const NO_NATIVE_RENDERER: &str = "No native GPU renderer draws the preview";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameGpuTime {
    Measured(u64),
    Unavailable(&'static str),
}

static LATEST: Mutex<Option<(FrameGpuTime, Instant)>> = Mutex::new(None);

pub fn latest() -> Option<FrameGpuTime> {
    LATEST
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .and_then(|(sample, at)| (at.elapsed() <= Duration::from_secs(3)).then_some(sample))
}

pub fn publish(sample: FrameGpuTime) {
    *LATEST.lock().unwrap_or_else(PoisonError::into_inner) = Some((sample, Instant::now()));
}

pub fn clear() {
    *LATEST.lock().unwrap_or_else(PoisonError::into_inner) = None;
}
