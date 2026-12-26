use crate::audio::mixdown::engine_mixes_all;
use crate::model::{Clip, ClipKind, ColourTransfer, MediaKind, Project, Renderer};
use crate::reference::timeline::selection::{TrackList, media_of, track_list};
use crate::render::output::active_sequence;
use crate::render::renderer::{effective, unavailable_reason};
use crate::retime::blend_for_clip;
use serde::{Deserialize, Serialize};

pub const PLANAR: i32 = 19;
pub const SEMIPLANAR: i32 = 21;
pub const P010: i32 = 54;
pub const SURFACE: i32 = 0x7f000789;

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
struct Encoder {
    name: String,
    formats: Vec<i32>,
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
                project.active_sequence_id, renderer, video.name, video.transfer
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
    let mut transfer = None;
    for clip in clips {
        let Some(next) = clip_transfer(&request.project, clip)? else {
            continue;
        };
        if transfer.replace(next).is_some_and(|old| old != next) {
            return Err("mixed HDR and SDR sources");
        }
    }
    let source = transfer.unwrap_or(3);
    if !request.hdr && source != 3 {
        return Err("HDR tone mapping");
    }
    let formats: &[i32] = match (renderer, request.hdr) {
        (Renderer::Software, true) => &[P010],
        (Renderer::Software | Renderer::Vulkan, false) => &[SEMIPLANAR, PLANAR],
        (Renderer::OpenGlEs, false) => &[SURFACE],
        _ => return Err("10-bit GPU surface"),
    };
    for encoder in &request.encoders {
        if let Some(&format) = formats.iter().find(|f| encoder.formats.contains(f)) {
            let convert_sdr = request.hdr && source == 3;
            return Ok(Video {
                renderer,
                name: encoder.name.clone(),
                format,
                transfer: if convert_sdr { 6 } else { source },
                convert_sdr,
            });
        }
    }
    Err("encoder input layout")
}

fn clip_transfer(project: &Project, clip: &Clip) -> Result<Option<i32>, &'static str> {
    match clip.kind {
        ClipKind::Title | ClipKind::Caption if clip.text.is_some() => return Ok(Some(3)),
        ClipKind::Title | ClipKind::Caption => return Err("missing text style"),
        ClipKind::Adjustment => return Ok(None),
        ClipKind::Generator => return Ok(Some(3)),
        ClipKind::Media => {}
    }
    let media = media_of(project, clip).ok_or("unresolved media")?;
    if media.kind == MediaKind::Image {
        return Ok(Some(3));
    }
    if media.kind != MediaKind::Video || blend_for_clip(clip) {
        return Err("non-video media or smooth retiming");
    }
    Ok(Some(match media.colour.map(|tags| tags.transfer) {
        Some(ColourTransfer::Hlg) => 7,
        Some(ColourTransfer::Pq) => 6,
        _ => 3,
    }))
}
