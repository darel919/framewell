use super::sink::{ChunkSink, FrameWindow, Measure, MeterSink, SampleSink, Sink};
use serde::Deserialize;

const MICROS_PER_SECOND: i64 = 1_000_000;

#[derive(Deserialize)]
#[serde(
    tag = "product",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Request {
    Peaks {
        rate_hz: u32,
        frames_per_peak: usize,
        first_peak: Option<i64>,
        last_peak: Option<i64>,
    },
    Window {
        rate_hz: u32,
        start_us: i64,
        end_us: i64,
        mono: bool,
    },
    Decibels {
        rate_hz: u32,
        window_ms: u32,
    },
    Stream {
        rate_hz: u32,
        start_us: i64,
    },
}

impl Request {
    pub fn parse(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|error| error.to_string())
    }

    pub fn rate_hz(&self) -> u32 {
        match *self {
            Self::Peaks { rate_hz, .. }
            | Self::Window { rate_hz, .. }
            | Self::Decibels { rate_hz, .. }
            | Self::Stream { rate_hz, .. } => rate_hz,
        }
    }

    pub fn start_us(&self) -> i64 {
        match *self {
            Self::Peaks {
                rate_hz,
                frames_per_peak,
                first_peak: Some(first),
                ..
            } => first * frames_per_peak as i64 * MICROS_PER_SECOND / i64::from(rate_hz),
            Self::Window { start_us, .. } | Self::Stream { start_us, .. } => start_us,
            Self::Peaks { .. } | Self::Decibels { .. } => 0,
        }
    }

    pub fn sink(&self, origin_us: i64) -> Box<dyn Sink> {
        match *self {
            Self::Peaks {
                rate_hz,
                frames_per_peak,
                first_peak,
                last_peak,
            } => peaks_sink(rate_hz, frames_per_peak, first_peak, last_peak, origin_us),
            Self::Window {
                rate_hz,
                start_us,
                end_us,
                mono,
            } => {
                let origin = frame_at(origin_us, rate_hz);
                Box::new(SampleSink::new(
                    frame_at(start_us, rate_hz) - origin,
                    frame_at(end_us, rate_hz) - origin,
                    mono,
                ))
            }
            Self::Decibels { rate_hz, window_ms } => Box::new(MeterSink::new(
                FrameWindow::ALL,
                0,
                window_frames(rate_hz, window_ms),
                Measure::Decibels {
                    sample_rate: rate_hz,
                    window_ms,
                },
            )),
            Self::Stream { .. } => Box::<ChunkSink>::default(),
        }
    }
}

fn peaks_sink(
    rate_hz: u32,
    frames_per_peak: usize,
    first_peak: Option<i64>,
    last_peak: Option<i64>,
    origin_us: i64,
) -> Box<dyn Sink> {
    let per_peak = frames_per_peak as i64;
    let window = match (first_peak, last_peak) {
        (Some(first), Some(last)) => FrameWindow {
            first: first * per_peak,
            end: (last + 1) * per_peak,
        },
        _ => FrameWindow::ALL,
    };
    Box::new(MeterSink::new(
        window,
        frame_at(origin_us, rate_hz),
        frames_per_peak,
        Measure::Peaks,
    ))
}

fn frame_at(us: i64, rate_hz: u32) -> i64 {
    us * i64::from(rate_hz) / MICROS_PER_SECOND
}

fn window_frames(rate_hz: u32, window_ms: u32) -> usize {
    let frames = u64::from(rate_hz) * u64::from(window_ms) / 1_000;
    frames.clamp(1, u64::from(u32::MAX)) as usize
}
