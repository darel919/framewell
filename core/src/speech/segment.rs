use super::tokens::{EOT, is_timestamp, timestamp_us};
use super::vocab::Vocab;
use crate::model::Keyframe;
use crate::retime::SpeedCurve;

const DEFAULT_CUE_US: i64 = 2_000_000;
const MAX_CUE_US: i64 = 6_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub start_us: i64,
    pub end_us: i64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClipMap {
    pub start_us: i64,
    pub source_in_us: i64,
    pub duration_us: i64,
    pub speed: f64,
    pub speed_keys: Vec<Keyframe>,
}

impl ClipMap {
    pub(super) fn source_end_us(&self) -> i64 {
        let span = match self.curve() {
            Some(curve) => curve.source_span(self.duration_us),
            None => (self.duration_us as f64 * self.speed).round() as i64,
        };
        self.source_in_us + span
    }

    fn timeline_us(&self, source_us: i64) -> i64 {
        let source_offset = source_us - self.source_in_us;
        let offset = match self.curve() {
            Some(curve) => ramped_offset(&curve, source_offset, self.duration_us),
            None => (source_offset as f64 / self.speed).round() as i64,
        };
        self.start_us + offset
    }

    fn curve(&self) -> Option<SpeedCurve> {
        if self.speed_keys.is_empty() {
            return None;
        }
        SpeedCurve::new(self.speed_keys.clone(), self.speed as f32).ok()
    }

    fn bounded(&self, start_us: i64, end_us: i64) -> (i64, i64) {
        let clip_end = self.start_us + self.duration_us;
        (start_us.max(self.start_us), end_us.min(clip_end))
    }
}

fn ramped_offset(curve: &SpeedCurve, source_offset: i64, duration_us: i64) -> i64 {
    let (mut low, mut high) = (0, duration_us);
    while low < high {
        let middle = low + (high - low) / 2;
        if curve.source_span(middle) < source_offset {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    low
}

pub fn window_spans(tokens: &[u32], vocab: &Vocab, window_us: i64) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut start = 0_i64;
    let mut text = Vec::new();
    for &token in tokens {
        if is_timestamp(token) {
            let at = timestamp_us(token);
            push_text(&mut spans, (start, at), &text, vocab);
            start = at;
            text.clear();
        } else if token < EOT {
            text.push(token);
        }
    }
    let end = (start + DEFAULT_CUE_US).min(window_us);
    push_text(&mut spans, (start, end), &text, vocab);
    spans
}

fn push_text(spans: &mut Vec<Span>, (start_us, end_us): (i64, i64), tokens: &[u32], vocab: &Vocab) {
    let text = vocab.decode(tokens);
    if !text.is_empty() && end_us > start_us {
        spans.push(Span {
            start_us,
            end_us,
            text,
        });
    }
}

pub fn timeline_spans(spans: Vec<Span>, window_source_us: i64, map: &ClipMap) -> Vec<Span> {
    spans
        .into_iter()
        .flat_map(|span| split_long(span, MAX_CUE_US))
        .filter_map(|span| {
            let start = map.timeline_us(window_source_us + span.start_us);
            let end = map.timeline_us(window_source_us + span.end_us);
            let (start_us, end_us) = map.bounded(start, end);
            (end_us > start_us).then_some(Span {
                start_us,
                end_us,
                text: span.text,
            })
        })
        .collect()
}

fn split_long(span: Span, max_us: i64) -> Vec<Span> {
    let duration = span.end_us - span.start_us;
    let words: Vec<&str> = span.text.split_whitespace().collect();
    let parts = (duration.max(1) as u64).div_ceil(max_us as u64) as usize;
    if parts == 1 || words.len() < parts {
        return vec![span];
    }
    let total = words.len();
    (0..parts)
        .map(|part| {
            let from = part * total / parts;
            let to = (part + 1) * total / parts;
            Span {
                start_us: span.start_us + duration * from as i64 / total as i64,
                end_us: span.start_us + duration * to as i64 / total as i64,
                text: words[from..to].join(" "),
            }
        })
        .collect()
}
