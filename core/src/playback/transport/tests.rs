use super::clock::played_frames;
use super::ring::Ring;
use super::*;
use crate::audio::mixdown::Files;
use crate::audio::mixdown::tests::{Constant, project};
use crate::media::decode::stream::Source;
use crate::media::ndk::{AudioOut, Fill};
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::thread;
use std::time::{Duration, Instant};

static FILL: Mutex<Option<Fill>> = Mutex::new(None);

struct Tone;

impl Files for Tone {
    fn pcm(&self, _uri: &str, _start_us: Us) -> Result<Box<dyn Source + Send>, String> {
        Ok(Box::new(Constant::new(48_000)))
    }
}

struct Device;

impl AudioOut for Device {
    fn start(&mut self) -> Result<(), String> {
        Ok(())
    }

    fn presented_frames(&self) -> Option<i64> {
        None
    }

    fn disconnected(&self) -> bool {
        false
    }
}

fn device(_rate: i32, fill: Fill) -> Result<Box<dyn AudioOut>, String> {
    *FILL.lock().unwrap() = Some(fill);
    Ok(Box::new(Device))
}

#[test]
fn queued_frames_are_not_counted_as_played() {
    assert_eq!(played_frames(10_000, 12_000, 11_000), 9_000);
    assert_eq!(played_frames(10_000, 12_000, 20_000), 10_000);
    assert_eq!(played_frames(100, 4_000, 0), 0);
}

#[test]
fn the_ring_applies_gain_pads_with_silence_and_reports_the_end() {
    let ring = Ring::default();
    ring.push(&[0.5, 0.5, 0.5, 0.5], &AtomicBool::new(false));
    ring.finish();
    let mut out = [1.0; 8];
    let taken = ring.take(&mut out, 0.5);
    assert_eq!(taken.frames, 2);
    assert!(taken.drained);
    assert_eq!(out, [0.25, 0.25, 0.25, 0.25, 0.0, 0.0, 0.0, 0.0]);
}

#[test]
fn playback_runs_to_the_end_of_the_timeline_and_stops_there() {
    let mut transport = Transport::with_files(project(), Arc::new(Tone), device);
    transport.play().unwrap();
    let mut out = vec![0.0; 2048];
    let mut heard = 0;
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut last = transport.status();
    while last.state == State::Playing {
        assert!(Instant::now() < deadline, "playback never ended");
        if let Some(fill) = FILL.lock().unwrap().as_mut() {
            fill(out.as_mut_slice());
            heard += out.iter().filter(|sample| **sample > 0.4).count();
        }
        thread::sleep(Duration::from_millis(1));
        last = transport.status();
    }
    assert_eq!(
        last,
        Status {
            state: State::Ended,
            position_us: 500_000
        }
    );
    assert_eq!(transport.status().state, State::Paused);
    assert!(heard > 40_000);
}
