use super::cover::{Cover, cover_at};
use crate::model::{Media, Project, Sequence, Us};
use crate::reference::timeline::selection::{TrackList, track_list};
use crate::reference::timeline::source::source_choice;
use crate::render::output::active_sequence;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const PREVIEW_HEIGHT: usize = 540;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceNeed {
    pub media_id: String,
    pub location: String,
    pub source_us: Us,
    pub width: usize,
    pub height: usize,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanRequest {
    project: Box<Project>,
    time_us: Us,
}

pub fn plan_json(request: PlanRequest) -> Result<Value, String> {
    let sequence = active_sequence(&request.project)?;
    let size = preview_size(sequence);
    let sources = needs(&request.project, request.time_us, size)?;
    Ok(json!({
        "width": size.0,
        "height": size.1,
        "sources": sources,
    }))
}

pub fn preview_size(sequence: &Sequence) -> (usize, usize) {
    let (width, height) = (sequence.width as usize, sequence.height as usize);
    if height <= PREVIEW_HEIGHT {
        return (width.max(1), height.max(1));
    }
    let scaled = (width * PREVIEW_HEIGHT + height / 2) / height;
    (scaled.max(2).next_multiple_of(2), PREVIEW_HEIGHT)
}

pub fn needs(
    project: &Project,
    time_us: Us,
    size: (usize, usize),
) -> Result<Vec<SourceNeed>, String> {
    let sequence = active_sequence(project)?;
    let mut found = Vec::new();
    for index in track_list(project, TrackList::VisibleVideo) {
        let track = &sequence.tracks[index];
        if let Some(Cover::Picture {
            media, source_us, ..
        }) = cover_at(project, track, time_us)?
        {
            found.push(need(media, source_us, size));
        }
    }
    Ok(found)
}

fn need(media: &Media, source_us: Us, size: (usize, usize)) -> SourceNeed {
    let (width, height) = fit(media, size);
    SourceNeed {
        media_id: media.id.clone(),
        location: source_choice(media, false).location().to_owned(),
        source_us,
        width,
        height,
    }
}

fn fit(media: &Media, (max_width, max_height): (usize, usize)) -> (usize, usize) {
    let (media_width, media_height) = (media.width as usize, media.height as usize);
    if media_width == 0 || media_height == 0 {
        return (max_width, max_height);
    }
    let scale = (max_width as f64 / media_width as f64)
        .min(max_height as f64 / media_height as f64)
        .min(1.0);
    let scaled = |value: usize| ((value as f64 * scale).round() as usize).max(1);
    (scaled(media_width), scaled(media_height))
}
