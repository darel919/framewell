use std::sync::{Mutex, PoisonError};

pub const NO_NATIVE_RENDERER: &str = "No native GPU renderer draws the preview";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameGpuTime {
    Measured(u64),
    Unavailable(&'static str),
}

static LATEST: Mutex<Option<FrameGpuTime>> = Mutex::new(None);

pub fn latest() -> Option<FrameGpuTime> {
    *LATEST.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn publish(sample: FrameGpuTime) {
    *LATEST.lock().unwrap_or_else(PoisonError::into_inner) = Some(sample);
}

pub fn clear() {
    *LATEST.lock().unwrap_or_else(PoisonError::into_inner) = None;
}
