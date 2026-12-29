mod audio;
mod video;

use super::join::{Group, join};
use crate::media::proxy::plan;
use serde::Deserialize;
use std::fs;

pub trait Host {
    fn progress(&self, fraction: f32) -> Result<bool, String>;
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    fd: i32,
    offset: i64,
    length: i64,
    start_us: i64,
    end_us: i64,
    selected_video_track_index: u32,
    target_height: usize,
    frame_rate: Option<f64>,
    encoders: Vec<Candidate>,
    output: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    name: String,
    formats: Vec<i32>,
    bitrate_range: (i32, i32),
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConcatRequest {
    output: String,
    segments: Vec<Part>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Part {
    path: String,
    length_us: i64,
}

pub enum Outcome {
    Done,
    Cancelled,
    Fallback(String),
}

pub enum Stop {
    Cancelled,
    Fallback(String),
}

impl From<String> for Stop {
    fn from(error: String) -> Self {
        Self::Fallback(error)
    }
}

struct Span {
    file: (i32, i64, i64),
    start_us: i64,
    end_us: i64,
}

impl Span {
    fn duration_us(&self) -> i64 {
        self.end_us - self.start_us
    }
}

pub fn encode(request: &Request, host: &dyn Host) -> Outcome {
    let span = Span {
        file: (request.fd, request.offset, request.length),
        start_us: request.start_us,
        end_us: request.end_us,
    };
    let parts = Parts::beside(&request.output);
    let result = write_segment(request, &span, host, &parts);
    parts.remove();
    match result {
        Ok(()) => Outcome::Done,
        Err(Stop::Cancelled) => Outcome::Cancelled,
        Err(Stop::Fallback(reason)) => Outcome::Fallback(reason),
    }
}

pub fn concat(request: &ConcatRequest) -> Result<(), String> {
    let lengths: Vec<i64> = request.segments.iter().map(|part| part.length_us).collect();
    let groups: Vec<Group> = request
        .segments
        .iter()
        .zip(plan::segment_offsets(&lengths))
        .map(|(part, offset_us)| Group {
            offset_us,
            files: vec![part.path.clone()],
        })
        .collect();
    join(&request.output, &groups)
}

fn write_segment(
    request: &Request,
    span: &Span,
    host: &dyn Host,
    parts: &Parts,
) -> Result<(), Stop> {
    let audio_written = audio::encode(span, host, &parts.audio)?;
    let video_written = video::encode(request, span, host, &parts.video)?;
    let files: Vec<String> = [(video_written, &parts.video), (audio_written, &parts.audio)]
        .into_iter()
        .filter(|(written, _)| *written)
        .map(|(_, path)| path.clone())
        .collect();
    if files.is_empty() {
        return Err(Stop::Fallback(
            "The proxy segment holds no audio or video".into(),
        ));
    }
    join(
        &request.output,
        &[Group {
            offset_us: 0,
            files,
        }],
    )
    .map_err(Stop::Fallback)
}

struct Parts {
    video: String,
    audio: String,
}

impl Parts {
    fn beside(output: &str) -> Self {
        Self {
            video: format!("{output}.video"),
            audio: format!("{output}.audio"),
        }
    }

    fn remove(&self) {
        let _ = fs::remove_file(&self.video);
        let _ = fs::remove_file(&self.audio);
    }
}
