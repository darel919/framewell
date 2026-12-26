use super::cover::{Cover, covers_at, text_at};
use crate::color::hdr::Hdr;
use crate::compositor::fade_gain;
use crate::model::{Media, MediaKind, Project, Sequence, TextStyle, Us};
use crate::reference::timeline::selection::{TrackList, track_list};
use crate::reference::timeline::source::source_choice;
use crate::render::output::active_sequence;
use crate::retime::TimedBlend;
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
    pub still: bool,
    #[serde(skip)]
    pub blend: Option<TimedBlend>,
    #[serde(skip)]
    pub hdr: Option<Hdr>,
    #[serde(skip)]
    pub source_revision: Option<u64>,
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
    let titles = if sequence.colour_policy.legacy {
        titles(&request.project, request.time_us)?
    } else {
        Vec::new()
    };
    Ok(json!({
        "width": size.0,
        "height": size.1,
        "titles": titles,
        "titleScale": size.1 as f32 / sequence.height.max(1) as f32,
    }))
}

#[derive(Serialize)]
pub struct TitleNeed<'a> {
    style: &'a TextStyle,
    alpha: f32,
}

fn titles(project: &Project, time_us: Us) -> Result<Vec<TitleNeed<'_>>, String> {
    let sequence = active_sequence(project)?;
    Ok(track_list(project, TrackList::VisibleVideo)
        .into_iter()
        .flat_map(|index| text_at(&sequence.tracks[index], time_us))
        .filter_map(|clip| {
            let style = clip.text.as_ref()?;
            Some(TitleNeed {
                style,
                alpha: fade_gain(clip, time_us),
            })
        })
        .collect())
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
        for cover in covers_at(project, &sequence.tracks[index], time_us)? {
            if let Cover::Picture {
                media,
                source_us,
                blend,
                ..
            } = cover
            {
                found.extend(picture_needs(media, source_us, blend, size));
            }
        }
    }
    Ok(found)
}

fn picture_needs(
    media: &Media,
    source_us: Us,
    blend: Option<TimedBlend>,
    size: (usize, usize),
) -> Vec<SourceNeed> {
    match blend {
        Some(blend) => [blend.lower_us, blend.upper_us]
            .map(|time| need(media, time, size, false))
            .into(),
        None => vec![need(media, source_us, size, false)],
    }
}

pub(crate) fn blended_need(
    media: &Media,
    source_us: Us,
    blend: Option<TimedBlend>,
    size: (usize, usize),
    use_proxies: bool,
) -> SourceNeed {
    let time = blend.map_or(source_us, |blend| blend.lower_us);
    SourceNeed {
        blend,
        ..need(media, time, size, use_proxies)
    }
}

pub(crate) fn need(
    media: &Media,
    source_us: Us,
    size: (usize, usize),
    use_proxies: bool,
) -> SourceNeed {
    let (width, height) = fit(media, size);
    let choice = source_choice(media, use_proxies);
    SourceNeed {
        media_id: media.id.clone(),
        location: choice.location().to_owned(),
        source_us,
        width,
        height,
        still: media.kind == MediaKind::Image,
        source_revision: media.source_revision,
        blend: None,
        hdr: if choice.is_proxy() {
            None
        } else {
            Hdr::of(media.colour)
        },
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
