use crate::model::ColourTags;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub media_id: String,
    pub name: String,
    pub source_uri: String,
    pub project_dir: String,
    pub duration_us: i64,
    pub source_height: u32,
    pub selected_video_track_index: u32,
    pub first_video_track_index: u32,
    #[serde(default)]
    pub attempts: u32,
    #[serde(default)]
    pub frame_rate: Option<f64>,
    #[serde(default)]
    pub source_fingerprint: String,
    #[serde(default)]
    pub source_colour: Option<ColourTags>,
}

pub fn head(queue: &str) -> Option<Job> {
    parse(queue).into_iter().next()
}

pub fn find(queue: &str, media_id: &str) -> Option<Job> {
    parse(queue)
        .into_iter()
        .find(|job| job.media_id == media_id)
}

pub fn add(queue: &str, job: Job) -> Result<String, String> {
    let mut jobs = parse(queue);
    jobs.retain(|existing| existing.media_id != job.media_id);
    jobs.push(job);
    encode(&jobs)
}

pub fn replace(queue: &str, job: Job) -> Result<String, String> {
    let jobs: Vec<Job> = parse(queue)
        .into_iter()
        .map(|existing| {
            if existing.media_id == job.media_id {
                job.clone()
            } else {
                existing
            }
        })
        .collect();
    encode(&jobs)
}

pub fn remove(queue: &str, media_id: &str) -> Result<String, String> {
    let mut jobs = parse(queue);
    jobs.retain(|existing| existing.media_id != media_id);
    encode(&jobs)
}

fn parse(queue: &str) -> Vec<Job> {
    serde_json::from_str(queue).unwrap_or_default()
}

fn encode(jobs: &[Job]) -> Result<String, String> {
    serde_json::to_string(jobs).map_err(|error| error.to_string())
}
