use super::decode::{Advance, WindowDecoder};
use super::mel;
use super::model::VOCAB_NAME;
use super::segment::{ClipMap, timeline_spans, window_spans};
use super::tokens::language_code;
use super::vocab::Vocab;
use super::windows::{Audio, WINDOW_US, is_silent};
use crate::model::Keyframe;
use crate::subtitle::Cue;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipSpec {
    pub start_us: i64,
    pub source_in_us: i64,
    pub duration_us: i64,
    pub speed: f64,
    #[serde(default)]
    pub speed_keys: Vec<Keyframe>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub processed_us: i64,
    pub complete: bool,
    pub fraction: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DecodeState {
    pub tokens: Vec<u32>,
    pub position: usize,
}

pub enum Step {
    Feed(DecodeState),
    Done,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Closed {
    pub cues: Vec<Cue>,
    pub languages: Vec<&'static str>,
    pub windows: u64,
    pub silent_windows: u64,
}

struct Pending {
    index: u64,
    decoder: Option<WindowDecoder>,
}

pub struct Run {
    vocab: Vocab,
    map: ClipMap,
    audio: Audio,
    windows: u64,
    silent_windows: u64,
    pending: Option<Pending>,
    cues: Vec<Cue>,
    languages: Vec<&'static str>,
}

impl Run {
    pub fn open(directory: &Path, clip: ClipSpec) -> Result<Self, String> {
        if clip.duration_us <= 0 || !(clip.speed.is_finite() && clip.speed > 0.0) {
            return Err("the clip needs a positive duration and speed".to_owned());
        }
        let vocab = load_vocab(&directory.join(VOCAB_NAME))?;
        let map = ClipMap {
            start_us: clip.start_us,
            source_in_us: clip.source_in_us,
            duration_us: clip.duration_us,
            speed: clip.speed,
            speed_keys: clip.speed_keys,
        };
        Ok(Self {
            vocab,
            audio: Audio::new(map.source_in_us, map.source_end_us()),
            map,
            windows: 0,
            silent_windows: 0,
            pending: None,
            cues: Vec::new(),
            languages: Vec::new(),
        })
    }

    pub fn set_origin(&mut self, origin_us: i64) {
        self.audio.set_origin(origin_us);
    }

    pub fn push(&mut self, interleaved: &[f32]) -> Result<Progress, String> {
        self.audio.push_stereo(interleaved)?;
        let span = (self.map.source_end_us() - self.map.source_in_us).max(1);
        let done = self.audio.processed_us() - self.map.source_in_us;
        Ok(Progress {
            fraction: (done as f64 / span as f64).clamp(0.0, 1.0),
            processed_us: self.audio.processed_us(),
            complete: self.audio.is_complete(),
        })
    }

    pub fn next_window(&mut self, flush: bool) -> Result<Option<Vec<f32>>, String> {
        if self.pending.is_some() {
            return Err("the previous window has not finished decoding".to_owned());
        }
        Ok(self
            .next_speech_window(flush)
            .map(|samples| mel::log_mel(&samples)))
    }

    fn next_speech_window(&mut self, flush: bool) -> Option<Vec<f32>> {
        while let Some(samples) = self.audio.take_window(flush) {
            let index = self.windows;
            self.windows += 1;
            if is_silent(&samples) {
                self.silent_windows += 1;
                continue;
            }
            self.pending = Some(Pending {
                index,
                decoder: None,
            });
            return Some(samples);
        }
        None
    }

    pub fn start_decode(&mut self, length: usize) -> Result<DecodeState, String> {
        let pending = self
            .pending
            .as_mut()
            .ok_or("no window is waiting to be decoded")?;
        let decoder = WindowDecoder::new(length)?;
        let state = decode_state(&decoder);
        pending.decoder = Some(decoder);
        Ok(state)
    }

    pub fn step_decode(&mut self, logits: &mut [f32]) -> Result<Step, String> {
        let decoder = self
            .pending
            .as_mut()
            .and_then(|pending| pending.decoder.as_mut())
            .ok_or("no window is being decoded")?;
        match decoder.advance(logits)? {
            Advance::Feed => Ok(Step::Feed(decode_state(decoder))),
            Advance::Finished => {
                self.finish_window();
                Ok(Step::Done)
            }
        }
    }

    fn finish_window(&mut self) {
        let Some(Pending {
            index,
            decoder: Some(decoder),
        }) = self.pending.take()
        else {
            return;
        };
        let window_source_us = self.map.source_in_us + index as i64 * WINDOW_US;
        let spans = window_spans(decoder.sampled(), &self.vocab, WINDOW_US);
        for span in timeline_spans(spans, window_source_us, &self.map) {
            self.cues.push(Cue {
                start_us: span.start_us,
                end_us: span.end_us,
                text: span.text,
            });
        }
        if let Some(code) = decoder.language().and_then(language_code)
            && self.languages.last() != Some(&code)
        {
            self.languages.push(code);
        }
    }

    pub fn closed(&self) -> Closed {
        Closed {
            cues: self.cues.clone(),
            languages: self.languages.clone(),
            windows: self.windows,
            silent_windows: self.silent_windows,
        }
    }
}

fn decode_state(decoder: &WindowDecoder) -> DecodeState {
    DecodeState {
        tokens: decoder.tokens().to_vec(),
        position: decoder.position(),
    }
}

fn load_vocab(path: &Path) -> Result<Vocab, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("{} is not readable: {error}", path.display()))?;
    let entries: BTreeMap<String, u32> =
        serde_json::from_str(&text).map_err(|error| error.to_string())?;
    Vocab::from_entries(entries.iter().map(|(symbol, id)| (symbol.as_str(), *id)))
}
