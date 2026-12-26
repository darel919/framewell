use super::clock::played_frames;
use super::ring::Ring;
use crate::audio::mixdown::{BLOCK, Files, Mixdown, RATE};
use crate::media::ndk::{AudioOut, Fill};
use crate::model::Us;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const PREFILL_SAMPLES: usize = 48_000 * 2 / 10;
const IDLE: Duration = Duration::from_millis(20);

pub(super) type OpenOutput = fn(i32, Fill) -> Result<Box<dyn AudioOut>, String>;
pub(super) type SharedFiles = Arc<dyn Files + Send + Sync>;

#[derive(Default)]
struct Pipe {
    ring: Ring,
    written: AtomicI64,
    consumed: AtomicI64,
    ended: AtomicBool,
    silenced: AtomicBool,
}

#[derive(Default)]
struct Shared {
    pipe: Arc<Pipe>,
    stop: AtomicBool,
    output: Mutex<Option<Box<dyn AudioOut>>>,
    failure: Mutex<Option<String>>,
}

pub(super) struct Run {
    pub(super) from_us: Us,
    shared: Arc<Shared>,
    worker: Option<JoinHandle<()>>,
}

pub(super) struct Job {
    pub(super) mixdown: Mixdown,
    pub(super) files: SharedFiles,
    pub(super) volume: Arc<AtomicU32>,
    pub(super) open: OpenOutput,
    pub(super) from_us: Us,
}

impl Run {
    pub(super) fn start(job: Job) -> Self {
        let shared = Arc::new(Shared::default());
        let from_us = job.from_us;
        let worker = {
            let shared = shared.clone();
            thread::spawn(move || work(&shared, job))
        };
        Self {
            from_us,
            shared,
            worker: Some(worker),
        }
    }

    pub(super) fn frames_played(&self) -> i64 {
        let pipe = &self.shared.pipe;
        let consumed = pipe.consumed.load(Ordering::Acquire);
        let written = pipe.written.load(Ordering::Acquire);
        let presented = self
            .shared
            .output
            .try_lock()
            .ok()
            .and_then(|output| output.as_ref().and_then(|stream| stream.presented_frames()))
            .unwrap_or(written);
        played_frames(consumed, written, presented)
    }

    pub(super) fn ended(&self) -> bool {
        self.shared.pipe.ended.load(Ordering::Acquire)
    }

    pub(super) fn disconnected(&self) -> bool {
        self.shared
            .output
            .try_lock()
            .is_ok_and(|output| output.as_ref().is_some_and(|stream| stream.disconnected()))
    }

    pub(super) fn failure(&self) -> Option<String> {
        lock(&self.shared.failure).clone()
    }

    fn signal_stop(&self) {
        self.shared.pipe.silenced.store(true, Ordering::Release);
        self.shared.stop.store(true, Ordering::Release);
    }

    pub(super) fn finish(mut self) {
        self.signal_stop();
        if let Some(worker) = self.worker.take() {
            worker.join().ok();
        }
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        self.signal_stop();
    }
}

fn lock<T>(value: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}

fn work(shared: &Shared, mut job: Job) {
    if let Err(error) = produce(shared, &mut job) {
        *lock(&shared.failure) = Some(error);
        shared.stop.store(true, Ordering::Release);
    }
    while !shared.stop.load(Ordering::Acquire) && !shared.pipe.ended.load(Ordering::Acquire) {
        thread::sleep(IDLE);
    }
    drop(lock(&shared.output).take());
}

fn produce(shared: &Shared, job: &mut Job) -> Result<(), String> {
    let output = (job.open)(RATE as i32, filler(&shared.pipe, &job.volume))?;
    *lock(&shared.output) = Some(output);
    let total = job.mixdown.frames();
    let mut started = false;
    for start in (0..total).step_by(BLOCK as usize) {
        if shared.stop.load(Ordering::Acquire) {
            return Ok(());
        }
        let end = (start + BLOCK).min(total);
        let mut block = vec![0.0; ((end - start) * 2) as usize];
        job.mixdown
            .mix(job.files.as_ref(), start, end, &mut block)?;
        shared.pipe.ring.push(&block, &shared.stop);
        if !started && shared.pipe.ring.len() >= PREFILL_SAMPLES {
            start_output(shared)?;
            started = true;
        }
    }
    shared.pipe.ring.finish();
    if started {
        Ok(())
    } else {
        start_output(shared)
    }
}

fn start_output(shared: &Shared) -> Result<(), String> {
    match lock(&shared.output).as_mut() {
        Some(output) => output.start(),
        None => Ok(()),
    }
}

fn filler(pipe: &Arc<Pipe>, volume: &Arc<AtomicU32>) -> Fill {
    let pipe = pipe.clone();
    let volume = volume.clone();
    Box::new(move |out: &mut [f32]| {
        if pipe.silenced.load(Ordering::Acquire) {
            out.fill(0.0);
            return;
        }
        let gain = f32::from_bits(volume.load(Ordering::Relaxed));
        let taken = pipe.ring.take(out, gain);
        pipe.written
            .fetch_add((out.len() / 2) as i64, Ordering::Release);
        pipe.consumed
            .fetch_add(taken.frames as i64, Ordering::Release);
        if taken.drained {
            pipe.ended.store(true, Ordering::Release);
        }
    })
}
