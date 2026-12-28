use super::cover::{Cover, covers_at, text_at};
use crate::color::hdr::Hdr;
use crate::compositor::fade_gain;
use crate::model::{Clip, ColourSignal, Media, MediaKind, Project, Sequence, TextStyle, Us};
use crate::reference::timeline::selection::{TrackList, track_list};
use crate::reference::timeline::source::{clip_colour, clip_source_choice, decoder_signal};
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
    pub video_track_index: Option<u32>,
    #[serde(skip)]
    pub blend: Option<TimedBlend>,
    #[serde(skip)]
    pub reversed: bool,
    #[serde(skip)]
    pub hdr: Option<Hdr>,
    #[serde(skip)]
    pub signal: ColourSignal,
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
    let titles = if sequence.colour_policy.legacy && !crate::matting::has_visible(&request.project)
    {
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
    needs_with_proxies(project, time_us, size, false)
}

pub fn needs_with_proxies(
    project: &Project,
    time_us: Us,
    size: (usize, usize),
    use_proxies: bool,
) -> Result<Vec<SourceNeed>, String> {
    let sequence = active_sequence(project)?;
    let mut found = Vec::new();
    for index in track_list(project, TrackList::VisibleVideo) {
        for cover in covers_at(project, &sequence.tracks[index], time_us)? {
            if let Cover::Picture {
                clip,
                media,
                source_us,
                blend,
            } = cover
            {
                found.extend(picture_needs(
                    media,
                    clip,
                    source_us,
                    blend,
                    size,
                    use_proxies,
                ));
            }
        }
    }
    Ok(found)
}

fn picture_needs(
    media: &Media,
    clip: &Clip,
    source_us: Us,
    blend: Option<TimedBlend>,
    size: (usize, usize),
    use_proxies: bool,
) -> Vec<SourceNeed> {
    let input = |time| SourceNeed {
        reversed: clip.reversed,
        ..need(media, clip, time, size, use_proxies)
    };
    match blend {
        Some(blend) => [blend.lower_us, blend.upper_us].map(input).into(),
        None => vec![input(source_us)],
    }
}

pub(crate) fn blended_need(
    media: &Media,
    clip: &Clip,
    source_us: Us,
    blend: Option<TimedBlend>,
    size: (usize, usize),
    use_proxies: bool,
) -> SourceNeed {
    let time = blend.map_or(source_us, |blend| blend.lower_us);
    SourceNeed {
        blend,
        reversed: clip.reversed,
        ..need(media, clip, time, size, use_proxies)
    }
}

pub(crate) fn need(
    media: &Media,
    clip: &Clip,
    source_us: Us,
    size: (usize, usize),
    use_proxies: bool,
) -> SourceNeed {
    let (width, height) = fit(media, size);
    let choice = clip_source_choice(media, clip, use_proxies);
    let original = !choice.is_proxy() && media.kind == MediaKind::Video;
    SourceNeed {
        media_id: media.id.clone(),
        location: choice.location().to_owned(),
        source_us,
        width,
        height,
        still: media.kind == MediaKind::Image,
        video_track_index: if media.kind != MediaKind::Video {
            None
        } else if choice.is_proxy() {
            media.selected_video_track_index.map(|_| 0)
        } else {
            media.selected_video_track_index
        },
        source_revision: media.source_revision,
        blend: None,
        reversed: false,
        hdr: original
            .then(|| Hdr::of(clip_colour(media, clip)))
            .flatten(),
        signal: if original {
            decoder_signal(media, clip)
        } else {
            ColourSignal::default()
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
