use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

const AHEAD_SAMPLES: usize = 48_000 * 2 * 4 / 10;
const WAIT: Duration = Duration::from_millis(20);

#[derive(Default)]
pub(super) struct Ring {
    inner: Mutex<Inner>,
    space: Condvar,
}

#[derive(Default)]
struct Inner {
    samples: VecDeque<f32>,
    finished: bool,
}

pub(super) struct Taken {
    pub(super) frames: usize,
    pub(super) drained: bool,
}

impl Ring {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn len(&self) -> usize {
        self.lock().samples.len()
    }

    pub(super) fn push(&self, block: &[f32], stop: &AtomicBool) {
        let mut inner = self.lock();
        while inner.samples.len() >= AHEAD_SAMPLES && !stop.load(Ordering::Acquire) {
            inner = self
                .space
                .wait_timeout(inner, WAIT)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        inner.samples.extend(block);
    }

    pub(super) fn finish(&self) {
        self.lock().finished = true;
    }

    pub(super) fn take(&self, out: &mut [f32], gain: f32) -> Taken {
        let Ok(mut inner) = self.inner.try_lock() else {
            out.fill(0.0);
            return Taken {
                frames: 0,
                drained: false,
            };
        };
        let count = inner.samples.len().min(out.len()) / 2 * 2;
        for (slot, sample) in out.iter_mut().zip(inner.samples.drain(..count)) {
            *slot = (sample * gain).clamp(-1.0, 1.0);
        }
        out[count..].fill(0.0);
        let drained = inner.finished && inner.samples.is_empty();
        drop(inner);
        self.space.notify_one();
        Taken {
            frames: count / 2,
            drained,
        }
    }
}
