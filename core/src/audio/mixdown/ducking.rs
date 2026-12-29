use super::{Files, RATE, frame};
use crate::audio::ducking_gain;
use crate::media::decode::sink::{Flow, FrameWindow, Measure, MeterSink, Sink};
use crate::media::decode::stream::Stream;
use crate::model::{Ducking, Media, Project, Us};
use crate::render::ducking::curve::{Span, source_db_of};
use crate::render::ducking::sources::{Source, track_sources};
use crate::render::ducking::window;
use crate::retime::SpeedCurve;

pub(super) const HORIZON_US: Us = 30_000_000;
const WARMUP_FACTOR: Us = 8;
const LONGEST_MS: f32 = 10_000.0;

type Measured = (Span, Vec<Option<f32>>);

pub(super) struct DuckPlan {
    ducking: Ducking,
    sources: Vec<Located>,
}

struct Located {
    uri: String,
    source: Source,
}

pub(super) fn plan(
    project: &Project,
    ducking: &Ducking,
    locate: &dyn Fn(&Media) -> String,
) -> Result<Option<DuckPlan>, String> {
    let sources: Vec<Located> = track_sources(project, &ducking.source_track_id)?
        .into_iter()
        .filter_map(|source| {
            let media = project.media.iter().find(|m| m.id == source.media_id)?;
            Some(Located {
                uri: locate(media),
                source,
            })
        })
        .collect();
    Ok((!sources.is_empty()).then(|| DuckPlan {
        ducking: ducking.clone(),
        sources,
    }))
}

pub(super) fn gain_at(gains: &[f32], time_us: Us) -> f32 {
    let position = time_us as f64 / window().window_us as f64;
    let index = position.floor();
    if index < 0.0 || index as usize >= gains.len() {
        return 1.0;
    }
    let low = index as usize;
    let high = (low + 1).min(gains.len() - 1);
    gains[low] + (gains[high] - gains[low]) * (position - index) as f32
}

impl DuckPlan {
    pub(super) fn uris(&self) -> impl Iterator<Item = &String> {
        self.sources.iter().map(|located| &located.uri)
    }

    pub(super) fn curve(
        &self,
        files: &dyn Files,
        from_us: Us,
        to_us: Us,
    ) -> Result<Vec<f32>, String> {
        let from = (from_us - self.warmup_us()).max(0);
        let mut measured = Vec::new();
        for located in &self.sources {
            measured.extend(measure(files, located, (from, to_us))?);
        }
        let decibels = source_db_of(
            to_us,
            measured
                .iter()
                .map(|(span, levels)| (span, levels.as_slice())),
        );
        Ok(ducking_gain(&decibels, window().window_ms, &self.ducking))
    }

    fn warmup_us(&self) -> Us {
        let longest = self.ducking.attack_ms.max(self.ducking.release_ms);
        if longest.is_finite() {
            longest.clamp(0.0, LONGEST_MS) as Us * 1_000 * WARMUP_FACTOR
        } else {
            0
        }
    }
}

fn measure(
    files: &dyn Files,
    located: &Located,
    range: (Us, Us),
) -> Result<Option<Measured>, String> {
    let source = &located.source;
    let (from, to) = (range.0.max(source.start_us), range.1.min(source.end_us));
    let Ok(curve) = SpeedCurve::new(source.speed_keys.clone(), source.speed) else {
        return Ok(None);
    };
    if from >= to {
        return Ok(None);
    }
    let window_us = window().window_us;
    let first = source.source_in_us + curve.source_span(from - source.start_us);
    let last = source.source_in_us + curve.source_span(to - source.start_us);
    let base = first.div_euclid(window_us) * window_us;
    let levels = decibels(files, &located.uri, base, last - base + window_us)?;
    let span = Span::of(source, source.source_in_us - base);
    Ok(Some((span, levels.into_iter().map(Some).collect())))
}

fn decibels(files: &dyn Files, uri: &str, start_us: Us, length_us: Us) -> Result<Vec<f32>, String> {
    let window = window();
    let mut stream = Stream::new(files.pcm(uri, start_us)?, RATE as u32);
    let skip = frame(start_us - stream.origin_us()).max(0);
    let measure = Measure::Decibels {
        sample_rate: RATE as u32,
        window_ms: window.window_ms,
    };
    let frames = RATE as usize * window.window_ms as usize / 1_000;
    let span = FrameWindow {
        first: skip,
        end: skip + frame(length_us),
    };
    let mut sink = MeterSink::new(span, 0, frames, measure);
    while let Some(chunk) = stream.next_chunk()? {
        if !chunk.is_empty() && sink.accept(&chunk) == Flow::Done {
            break;
        }
    }
    Ok(sink.finish())
}
