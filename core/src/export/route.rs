use crate::audio::mixdown::engine_mixes_all;
use crate::model::{Clip, ClipKind, ColourTransfer, MediaKind, Project, Renderer};
use crate::reference::timeline::selection::{TrackList, media_of, track_list};
use crate::render::output::active_sequence;
use crate::render::renderer::{effective, unavailable_reason};
use serde::{Deserialize, Serialize};

pub const PLANAR: i32 = 19;
pub const SEMIPLANAR: i32 = 21;
pub const P010: i32 = 54;
pub const SURFACE: i32 = 0x7f000789;
const MAIN10: &[i32] = &[P010];
const SURFACE_ONLY: &[i32] = &[SURFACE];
pub(crate) const BUFFERS: &[i32] = &[SEMIPLANAR, PLANAR];
pub(crate) const SDR: i32 = 3;
const PQ: i32 = 6;
const HLG: i32 = 7;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    project: Box<Project>,
    software: bool,
    retry_renderer: Option<Renderer>,
    hdr: bool,
    audio_only: bool,
    encoders: Vec<Encoder>,
}

#[derive(Deserialize)]
pub(crate) struct Encoder {
    name: String,
    formats: Vec<i32>,
}

pub(crate) fn encoder_input(encoders: &[Encoder], formats: &[i32]) -> Option<(String, i32)> {
    encoders.iter().find_map(|encoder| {
        let &format = formats
            .iter()
            .find(|format| encoder.formats.contains(format))?;
        Some((encoder.name.clone(), format))
    })
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Video {
    pub renderer: Renderer,
    pub name: String,
    pub format: i32,
    pub transfer: i32,
    pub convert_sdr: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Route {
    renderer: Renderer,
    unavailable: bool,
    checkpoint: String,
    video: Option<Video>,
    native_audio: bool,
    compatibility: Option<&'static str>,
}

pub fn route(request: Request) -> Result<Route, String> {
    let project = &request.project;
    let renderer = if request.software {
        Renderer::Software
    } else {
        effective(request.retry_renderer.unwrap_or(project.renderer)).renderer
    };
    let unavailable = !request.audio_only && unavailable_reason(renderer).is_some();
    let mut route = Route {
        renderer,
        unavailable,
        checkpoint: format!("{}|media3", project.active_sequence_id),
        video: None,
        native_audio: false,
        compatibility: None,
    };
    if request.audio_only || unavailable {
        return Ok(route);
    }
    let sequence = active_sequence(project)?;
    let visible = track_list(project, TrackList::VisibleVideo);
    let clips = visible.iter().flat_map(|&i| &sequence.tracks[i].clips);
    let result = video_plan(&request, renderer, clips);
    match result {
        Ok(video) => {
            route.checkpoint = format!(
                "{}|{:?}|{}|{}",
                project.active_sequence_id, video.renderer, video.name, video.transfer
            );
            route.video = Some(video);
            route.native_audio = engine_mixes_all(project);
        }
        Err(reason) => {
            route.unavailable = renderer != Renderer::OpenGlEs;
            route.compatibility = (!route.unavailable).then_some(reason);
        }
    }
    Ok(route)
}

fn video_plan<'a>(
    request: &Request,
    renderer: Renderer,
    clips: impl Iterator<Item = &'a Clip>,
) -> Result<Video, &'static str> {
    let source = source_transfer(request, clips)?;
    let (renderer, formats) = match (renderer, request.hdr) {
        (_, true) => (Renderer::Software, MAIN10),
        (Renderer::OpenGlEs, false) => (renderer, SURFACE_ONLY),
        (_, false) => (renderer, BUFFERS),
    };
    let (name, format) = encoder_input(&request.encoders, formats).ok_or("encoder input layout")?;
    let convert_sdr = request.hdr && source == SDR;
    Ok(Video {
        renderer,
        name,
        format,
        transfer: output_transfer(request.hdr, convert_sdr, source),
        convert_sdr,
    })
}

fn source_transfer<'a>(
    request: &Request,
    clips: impl Iterator<Item = &'a Clip>,
) -> Result<i32, &'static str> {
    let mut transfer = None;
    for clip in clips {
        let Some(next) = clip_transfer(&request.project, clip)? else {
            continue;
        };
        if transfer.replace(next).is_some_and(|old| old != next) && request.hdr {
            return Err("mixed HDR and SDR sources");
        }
    }
    Ok(transfer.unwrap_or(SDR))
}

fn output_transfer(hdr: bool, convert_sdr: bool, source: i32) -> i32 {
    match (hdr, convert_sdr) {
        (false, _) => SDR,
        (true, true) => PQ,
        (true, false) => source,
    }
}

fn clip_transfer(project: &Project, clip: &Clip) -> Result<Option<i32>, &'static str> {
    match clip.kind {
        ClipKind::Title | ClipKind::Caption if clip.text.is_some() => return Ok(Some(SDR)),
        ClipKind::Title | ClipKind::Caption => return Err("missing text style"),
        ClipKind::Adjustment => return Ok(None),
        ClipKind::Generator => return Ok(Some(SDR)),
        ClipKind::Media => {}
    }
    let media = media_of(project, clip).ok_or("unresolved media")?;
    if media.kind == MediaKind::Image {
        return Ok(Some(SDR));
    }
    if media.kind != MediaKind::Video {
        return Err("non-video media");
    }
    Ok(Some(match media.colour.map(|tags| tags.transfer) {
        Some(ColourTransfer::Hlg) => HLG,
        Some(ColourTransfer::Pq) => PQ,
        _ => SDR,
    }))
}
