use super::{
    content::Content, delivery::DeliveryTarget, identity::Preset, issue::Hold, range::ExportRange,
};
use crate::audio::mixdown::engine_mixes_all;
use crate::model::{Clip, ColourIntent, ColourTransfer, Project, Renderer};
use crate::reference::timeline::selection::{TrackList, track_list};
use crate::render::hdr_display::{
    SequenceMaster, has_hdr_contributor_within, sequence_master, window_clips,
};
use crate::render::output::active_sequence;
use crate::render::renderer::{effective, unavailable_reason};
use hold::RouteProblem;
use problems::{
    lut_checkpoint, lut_precision_problem, lut_problem, media3_held_hdr, still_problem,
};
use serde::{Deserialize, Serialize};
use target::resolve_target;
use tone::require_native_tone;

mod decision;
mod hold;
mod problems;
mod target;
#[cfg(test)]
mod tests;
mod tone;

pub const PLANAR: i32 = 19;
pub const SEMIPLANAR: i32 = 21;
pub const P010: i32 = 54;
pub const SURFACE: i32 = 0x7f000789;
const MAIN10: &[i32] = &[P010];
const SURFACE_ONLY: &[i32] = &[SURFACE];
const VULKAN_SURFACE_COLOUR_PARITY_VERIFIED: bool = false;
pub(crate) const BUFFERS: &[i32] = &[SEMIPLANAR, PLANAR];
pub(crate) const SDR: i32 = 3;
const SOFTWARE_HDR_DELIVERY: &str =
    "HDR delivery uses Software because the GPU encoder paths output RGBA8 SDR.";
const SOFTWARE_LEGACY_COMPOSITION: &str =
    "This legacy sequence uses Software for mixed or HDR signals.";
const SOFTWARE_INPUT_INTERPRETATION: &str =
    "A saved input interpretation uses the native Software compositor.";
const SOFTWARE_HELD_FRAMES: &str = "Held dissolve frames use the native Software compositor.";
const SOFTWARE_SDR_ENCODER: &str =
    "This GPU route has no compatible SDR encoder input. The same SDR target uses Software.";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    project: Box<Project>,
    software: bool,
    retry_renderer: Option<Renderer>,
    preset: Preset,
    range: Option<ExportRange>,
    audio_only: bool,
    encoders: Vec<Encoder>,
    #[serde(default)]
    hdr_override: Option<String>,
    #[serde(default)]
    experimental_zero_copy: bool,
}

#[derive(Deserialize)]
pub(crate) struct Encoder {
    name: String,
    formats: Vec<i32>,
    #[serde(default)]
    profiles: Vec<i32>,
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
    #[serde(default)]
    pub zero_copy: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback: Option<Box<Video>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Route {
    renderer: Renderer,
    requested: Renderer,
    unavailable: bool,
    checkpoint: String,
    video: Option<Video>,
    native_audio: bool,
    compatibility: Option<&'static str>,
    problem_code: Option<&'static str>,
    problem: Option<Hold>,
    target: Option<DeliveryTarget>,
    zero_copy_requested: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    render_decision: Option<decision::RenderDecision>,
}

pub fn route(request: Request) -> Result<Route, String> {
    let facts = decision::Facts::of(&request);
    decision::finish(choose(request)?, facts)
}

fn choose(request: Request) -> Result<Route, String> {
    let project = &request.project;
    let renderer = if request.software {
        Renderer::Software
    } else {
        effective(request.retry_renderer.unwrap_or(project.renderer)).renderer
    };
    let mut route = Route {
        renderer,
        requested: renderer,
        unavailable: false,
        checkpoint: format!(
            "{}|media3|delivery-v2|composite-v2",
            project.active_sequence_id
        ),
        video: None,
        native_audio: false,
        compatibility: None,
        problem_code: None,
        problem: None,
        target: None,
        zero_copy_requested: request.experimental_zero_copy
            && !request.audio_only
            && renderer == Renderer::Vulkan,
        render_decision: None,
    };
    let sequence = active_sequence(project)?;
    let reversed_ids: Vec<_> = sequence
        .tracks
        .iter()
        .flat_map(|track| &track.clips)
        .filter(|clip| clip.reversed)
        .map(|clip| clip.id.as_str())
        .collect();
    if !reversed_ids.is_empty() {
        let directions = serde_json::to_string(&reversed_ids).map_err(|error| error.to_string())?;
        route.checkpoint.push_str("|reverse-v1:");
        route
            .checkpoint
            .push_str(&super::digest::of_text(&directions));
    }
    if request.audio_only {
        return Ok(require_native_tone(route, sequence));
    }
    route.checkpoint.push_str("|frame-evidence-v1");
    let visible = track_list(project, TrackList::VisibleVideo);
    let policy = &sequence.colour_policy;
    if !policy.legacy && policy.master().is_none() {
        return Ok(route.hold(RouteProblem::UnresolvedTarget, request.range));
    }
    let window = request.range.map(|range| (range.start_us, range.end_us));
    if crate::matting::export_problem(project, window).is_some() {
        return Ok(route.hold(RouteProblem::MatteUnsupported, request.range));
    }
    let clips: Vec<&Clip> = visible
        .iter()
        .filter_map(|&i| sequence.tracks.get(i))
        .flat_map(|track| window_clips(track, window))
        .collect();
    if let Some(problem) = lut_problem(project, &clips) {
        return Ok(route.hold(problem, request.range));
    }
    if let Some(luts) = lut_checkpoint(&clips)? {
        route.checkpoint.push_str(&luts);
    }
    let managed = !policy.legacy && !policy.is_default();
    let content = match Content::classify(project, clips.iter().copied(), managed) {
        Ok(content) => content,
        Err(_) => return Ok(route.hold(RouteProblem::ContentUnsupported, request.range)),
    };
    let target = match resolve_target(&request, policy, &content) {
        Ok(target) => target,
        Err(problem) => return Ok(route.hold(problem, request.range)),
    };
    if let Some(problem) = still_problem(project, &clips, &target) {
        return Ok(route.hold(problem, request.range));
    }
    if let Some(problem) = lut_precision_problem(project, &clips, &target) {
        return Ok(route.hold(problem, request.range));
    }
    route
        .checkpoint
        .push_str(&serde_json::to_string(&target).map_err(|e| e.to_string())?);
    if matches!(policy.master(), Some(ColourIntent::Pq | ColourIntent::Hlg))
        || target.output_transform.is_some()
    {
        let revision = crate::render::mastering::HDR_GRAPHICS_MAPPING_REVISION;
        route.checkpoint.push_str(&format!(
            "|hdr-graphics-v{revision}:{}",
            policy.graphics_white_nits()
        ));
    }
    route.target = Some(target.clone());
    let reversed = clips.iter().any(|clip| clip.reversed);
    let route = configure_route(route, &request, &content, &target, reversed);
    let route = media3_held_hdr(route, project, window, request.range)?;
    Ok(require_native_tone(route, sequence))
}

impl Route {
    fn hold(mut self, problem: RouteProblem, range: Option<ExportRange>) -> Self {
        self.unavailable = true;
        self.problem_code = Some(problem.code());
        self.problem = Some(problem.hold(range));
        self
    }
}

fn configure_route(
    mut route: Route,
    request: &Request,
    content: &Content,
    target: &DeliveryTarget,
    reversed: bool,
) -> Route {
    let renderer = route.renderer;
    if let Some(element) = &content.unresolved_element {
        let problem = RouteProblem::SourceInterpretationUnresolved(element.clone());
        return route.hold(problem, request.range);
    }
    if let Some(element) = &content.unsupported_element {
        let problem = RouteProblem::SourceInterpretationUnsupported(element.clone());
        return route.hold(problem, request.range);
    }
    let managed = crate::render::mastering::managed(&request.project);
    let window = request.range.map(|range| (range.start_us, range.end_us));
    let native_hold = crate::playback::dissolve::requires_native_hold(&request.project, window);
    if content.native_interpretation || native_hold {
        route.checkpoint.push_str(&format!(
            "|native-software-v1:interpretation={}:held={native_hold}",
            content.native_interpretation
        ));
    }
    let mut mattes = crate::matting::visible_clips(&request.project, window).peekable();
    let (native_renderer, compatibility) = if content.native_interpretation {
        (Renderer::Software, Some(SOFTWARE_INPUT_INTERPRETATION))
    } else if native_hold {
        (Renderer::Software, Some(SOFTWARE_HELD_FRAMES))
    } else if mattes.peek().is_some() {
        route.checkpoint.push_str("|background-matte-v1");
        for matte in mattes.filter_map(|clip| clip.background_matte.as_ref()) {
            route.checkpoint.push('|');
            route.checkpoint.push_str(&matte.mask_digest);
        }
        (
            Renderer::Software,
            Some("Background matting uses the shared Software compositor."),
        )
    } else {
        composing_renderer(renderer, request, content, target, managed)
    };
    route.compatibility = compatibility;
    if unavailable_reason(native_renderer).is_some() {
        return route.hold(RouteProblem::RendererUnavailable, request.range);
    }
    let video = video_plan(&request.encoders, native_renderer, target).or_else(|reason| {
        if (managed || reversed) && native_renderer != Renderer::Software && target.depth == 8 {
            let video = video_plan(&request.encoders, Renderer::Software, target)?;
            route.compatibility = Some(SOFTWARE_SDR_ENCODER);
            Ok(video)
        } else {
            Err(reason)
        }
    });
    match video {
        Ok(video) => {
            let video = if route.zero_copy_requested {
                with_zero_copy(video, request, target, reversed)
            } else {
                video
            };
            route.renderer = video.renderer;
            route.checkpoint.push_str(&format!(
                "|native-grid-v1|{:?}|{}|{}",
                video.renderer, video.name, video.format
            ));
            if managed && video.renderer != Renderer::Software {
                route.checkpoint.push_str("|managed-gpu-v2");
            }
            route.video = Some(video);
            route.native_audio = engine_mixes_all(&request.project);
        }
        Err(_) if reversed => {
            return route.hold(RouteProblem::ReverseNeedsNative, request.range);
        }
        Err(reason)
            if !managed
                && target.depth == 8
                && native_renderer == Renderer::OpenGlEs
                && request
                    .encoders
                    .iter()
                    .any(|encoder| encoder.profiles.contains(&target.android_profile)) =>
        {
            route.compatibility = Some(reason.code());
        }
        Err(problem) => return route.hold(problem, request.range),
    }
    route
}

fn composing_renderer(
    requested: Renderer,
    request: &Request,
    content: &Content,
    target: &DeliveryTarget,
    managed: bool,
) -> (Renderer, Option<&'static str>) {
    if requested == Renderer::Software {
        return (requested, None);
    }
    if content.native_interpretation {
        return (Renderer::Software, Some(SOFTWARE_INPUT_INTERPRETATION));
    }
    if target.depth > 8 {
        return (Renderer::Software, Some(SOFTWARE_HDR_DELIVERY));
    }
    if !managed {
        let project = &request.project;
        let window = request.range.map(|range| (range.start_us, range.end_us));
        let hdr_master = matches!(
            sequence_master(project),
            SequenceMaster::Pq | SequenceMaster::Hlg
        );
        if hdr_master || content.mixed_transfers || has_hdr_contributor_within(project, window) {
            return (Renderer::Software, Some(SOFTWARE_LEGACY_COMPOSITION));
        }
    }
    (requested, None)
}

fn video_plan(
    encoders: &[Encoder],
    renderer: Renderer,
    target: &DeliveryTarget,
) -> Result<Video, RouteProblem> {
    let formats = match (renderer, target.depth) {
        (_, 10) => MAIN10,
        (Renderer::OpenGlEs, _) => SURFACE_ONLY,
        _ => BUFFERS,
    };
    encoder_video(encoders, renderer, target, formats)
}

fn encoder_video(
    encoders: &[Encoder],
    renderer: Renderer,
    target: &DeliveryTarget,
    formats: &[i32],
) -> Result<Video, RouteProblem> {
    let (name, format) = encoders
        .iter()
        .filter(|encoder| encoder.profiles.contains(&target.android_profile))
        .find_map(|encoder| encoder_input(std::slice::from_ref(encoder), formats))
        .ok_or(RouteProblem::NoEncoderForProfile)?;
    Ok(Video {
        renderer,
        name,
        format,
        transfer: target.android_transfer(),
        convert_sdr: false,
        zero_copy: false,
        fallback: None,
    })
}

fn with_zero_copy(
    copy: Video,
    request: &Request,
    target: &DeliveryTarget,
    reversed: bool,
) -> Video {
    if reversed || copy.renderer != Renderer::Vulkan || !zero_copy_eligible(target) {
        return copy;
    }
    match encoder_video(&request.encoders, Renderer::Vulkan, target, SURFACE_ONLY) {
        Ok(surface) => Video {
            zero_copy: true,
            fallback: Some(Box::new(copy)),
            ..surface
        },
        Err(_) => copy,
    }
}

pub(super) fn zero_copy_eligible(target: &DeliveryTarget) -> bool {
    VULKAN_SURFACE_COLOUR_PARITY_VERIFIED
        && target.depth == 8
        && target.colour_transfer() == ColourTransfer::Sdr
        && target.android_standard() == 1
        && target.android_range() == 2
        && target.android_transfer() == SDR
}
