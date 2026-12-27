use super::{
    content::{Content, element_name},
    delivery::DeliveryTarget,
    identity::Preset,
    range::ExportRange,
};
use crate::audio::mixdown::engine_mixes_all;
use crate::color::lut::{CHANGED_RECORD, check_record};
use crate::color::still::{hdr_limitation, inspect_path};
use crate::model::{
    Clip, ClipKind, ColourIntent, ColourTransfer, MediaKind, Project, Renderer,
    SequenceColourPolicy,
};
use crate::reference::timeline::selection::{TrackList, media_of, track_list};
use crate::render::hdr_display::{
    SequenceMaster, has_hdr_contributor_within, sequence_master, window_clips,
};
use crate::render::output::active_sequence;
use crate::render::renderer::{effective, unavailable_reason};
use serde::{Deserialize, Serialize};
use tone::require_native_tone;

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
const UNRESOLVED_TARGET: &str = "Choose a sequence colour target before exporting this sequence.";
const SDR_SEQUENCE_OVERRIDE: &str =
    "This HDR delivery on an SDR sequence needs an explicit PQ or HLG output transform.";
const SOFTWARE_HDR_DELIVERY: &str =
    "HDR delivery uses Software because the GPU encoder paths output RGBA8 SDR.";
const SOFTWARE_LEGACY_COMPOSITION: &str =
    "This legacy sequence uses Software for mixed or HDR signals.";
const REVERSE_NEEDS_NATIVE: &str = "Reverse playback requires a native video encoder route. Choose Software or a compatible delivery preset.";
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
    unavailable: bool,
    checkpoint: String,
    video: Option<Video>,
    native_audio: bool,
    compatibility: Option<&'static str>,
    problem: Option<String>,
    target: Option<DeliveryTarget>,
    zero_copy_requested: bool,
}

pub fn route(request: Request) -> Result<Route, String> {
    let project = &request.project;
    let renderer = if request.software {
        Renderer::Software
    } else {
        effective(request.retry_renderer.unwrap_or(project.renderer)).renderer
    };
    let mut route = Route {
        renderer,
        unavailable: false,
        checkpoint: format!("{}|media3|delivery-v2", project.active_sequence_id),
        video: None,
        native_audio: false,
        compatibility: None,
        problem: None,
        target: None,
        zero_copy_requested: request.experimental_zero_copy
            && !request.audio_only
            && renderer == Renderer::Vulkan,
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
    let visible = track_list(project, TrackList::VisibleVideo);
    let policy = &sequence.colour_policy;
    if !policy.legacy && policy.master().is_none() {
        return Ok(route.hold(UNRESOLVED_TARGET));
    }
    let window = request.range.map(|range| (range.start_us, range.end_us));
    if let Some(problem) = crate::matting::export_problem(project, window) {
        return Ok(route.hold(problem));
    }
    let clips: Vec<&Clip> = visible
        .iter()
        .filter_map(|&i| sequence.tracks.get(i))
        .flat_map(|track| window_clips(track, window))
        .collect();
    if let Some(problem) = lut_problem(project, &clips) {
        return Ok(route.hold(problem));
    }
    let managed = !policy.legacy && !policy.is_default();
    let content = match Content::classify(project, clips.iter().copied(), managed) {
        Ok(content) => content,
        Err(problem) => return Ok(route.hold(problem)),
    };
    let target = match resolve_target(&request, policy, &content) {
        Ok(target) => target,
        Err(problem) => return Ok(route.hold(problem)),
    };
    if let Some(problem) = still_problem(project, &clips, &target) {
        return Ok(route.hold(problem));
    }
    route
        .checkpoint
        .push_str(&serde_json::to_string(&target).map_err(|e| e.to_string())?);
    if matches!(policy.master(), Some(ColourIntent::Pq | ColourIntent::Hlg)) {
        let revision = crate::render::mastering::HDR_GRAPHICS_MAPPING_REVISION;
        route.checkpoint.push_str(&format!(
            "|hdr-graphics-v{revision}:{}",
            policy.graphics_white_nits()
        ));
    }
    route.target = Some(target.clone());
    let reversed = clips.iter().any(|clip| clip.reversed);
    let route = configure_route(route, &request, &content, &target, reversed);
    Ok(require_native_tone(route, sequence))
}

fn lut_problem(project: &Project, clips: &[&Clip]) -> Option<String> {
    clips.iter().find_map(|clip| {
        let path = clip.lut_path.as_deref()?;
        let problem = lut_record_problem(path)?;
        let name = element_name(clip, media_of(project, clip));
        Some(format!("{name}: {problem}"))
    })
}

fn still_problem(project: &Project, clips: &[&Clip], target: &DeliveryTarget) -> Option<String> {
    if target.colour_transfer() == ColourTransfer::Sdr {
        return None;
    }
    clips.iter().find_map(|clip| {
        if clip.kind != ClipKind::Media {
            return None;
        }
        let media = media_of(project, clip)?;
        if media.kind != MediaKind::Image {
            return None;
        }
        let report = inspect_path(&media.uri)?;
        let reason = hdr_limitation(&report)?;
        let name = element_name(clip, Some(media));
        Some(format!(
            "{name} cannot be delivered as HDR because {reason}. Replace it or deliver SDR."
        ))
    })
}

fn lut_record_problem(path: &str) -> Option<&'static str> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Some(CHANGED_RECORD);
    };
    check_record(path, &text).err()
}

impl Route {
    fn hold(mut self, problem: impl Into<String>) -> Self {
        self.unavailable = true;
        self.problem = Some(problem.into());
        self
    }
}

fn resolve_target(
    request: &Request,
    policy: &SequenceColourPolicy,
    content: &Content,
) -> Result<DeliveryTarget, String> {
    let preset = &request.preset;
    if !policy.is_supported() {
        return Err("The sequence uses an unsupported colour policy.".to_owned());
    }
    if !preset.hdr {
        return DeliveryTarget::resolve(preset, ColourTransfer::Sdr).map_err(str::to_owned);
    }
    let transfer = match policy.master() {
        Some(ColourIntent::Pq) => ColourTransfer::Pq,
        Some(ColourIntent::Hlg) => ColourTransfer::Hlg,
        Some(ColourIntent::Rec709) => return resolve_sdr_override(request),
        _ if policy.legacy => return match_source(request, content),
        _ => {
            return Err(
                "The HDR target is unresolved. Choose an explicit sequence target.".to_owned(),
            );
        }
    };
    DeliveryTarget::resolve(preset, transfer).map_err(str::to_owned)
}

fn resolve_sdr_override(request: &Request) -> Result<DeliveryTarget, String> {
    let transfer = match request.hdr_override.as_deref() {
        Some("pq") => ColourTransfer::Pq,
        Some("hlg") => ColourTransfer::Hlg,
        _ => return Err(SDR_SEQUENCE_OVERRIDE.to_owned()),
    };
    DeliveryTarget::resolve_sdr_override(&request.preset, transfer).map_err(str::to_owned)
}

fn match_source(request: &Request, content: &Content) -> Result<DeliveryTarget, String> {
    if let Some(element) = &content.unknown_transfer_element {
        return Err(format!(
            "HDR target is unresolved because {element} has no supported source transfer. Choose an explicit sequence target."
        ));
    }
    if content.mixed_transfers {
        let first = content
            .first_video_element
            .as_deref()
            .unwrap_or("the first video element");
        let mixed = content
            .mixed_element
            .as_deref()
            .unwrap_or("another video element");
        return Err(format!(
            "HDR target is unresolved because source transfers disagree between {first} and {mixed}. Choose an explicit sequence target."
        ));
    }
    match content.video_transfer {
        Some(transfer @ (ColourTransfer::Pq | ColourTransfer::Hlg)) => {
            DeliveryTarget::resolve(&request.preset, transfer).map_err(str::to_owned)
        }
        Some(ColourTransfer::Sdr) => resolve_sdr_override(request),
        _ => Err("The HDR target is unresolved. Choose an explicit sequence target.".to_owned()),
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
        return route.hold(format!(
            "Resolve the source colour interpretation for {element} before exporting this sequence."
        ));
    }
    if let Some(element) = &content.unsupported_element {
        return route.hold(format!(
            "The export renderer cannot apply the selected source interpretation for {element}."
        ));
    }
    let managed = crate::render::mastering::managed(&request.project);
    let window = request.range.map(|range| (range.start_us, range.end_us));
    let mut mattes = crate::matting::visible_clips(&request.project, window).peekable();
    let (native_renderer, compatibility) = if mattes.peek().is_some() {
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
        return route.hold("The requested renderer is unavailable.");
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
        Err(reason) if reversed => return route.hold(format!("{REVERSE_NEEDS_NATIVE} {reason}")),
        Err(reason)
            if !managed
                && target.depth == 8
                && native_renderer == Renderer::OpenGlEs
                && request
                    .encoders
                    .iter()
                    .any(|encoder| encoder.profiles.contains(&target.android_profile)) =>
        {
            route.compatibility = Some(reason);
        }
        Err(reason) => return route.hold(reason),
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
) -> Result<Video, &'static str> {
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
) -> Result<Video, &'static str> {
    let (name, format) = encoders
        .iter()
        .filter(|encoder| encoder.profiles.contains(&target.android_profile))
        .find_map(|encoder| encoder_input(std::slice::from_ref(encoder), formats))
        .ok_or("No encoder supports the requested delivery profile and input layout.")?;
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

#[cfg(test)]
#[test]
fn managed_mixed_content_keeps_gpu_for_sdr_and_uses_software_for_main10() {
    let request: Request = serde_json::from_value(serde_json::json!({
        "project": {},
        "software": false,
        "preset": {
            "id": "mixed", "videoMime": "video/hevc", "videoBitrate": 12_000_000,
            "frameRate": {"num": 30, "den": 1}, "hdr": false, "shortEdge": 1080
        },
        "audioOnly": false,
        "encoders": []
    }))
    .expect("route request");
    let mixed = Content {
        mixed_transfers: true,
        ..Content::default()
    };
    let sdr = DeliveryTarget::resolve(&request.preset, ColourTransfer::Sdr).expect("SDR target");
    let pq = DeliveryTarget::resolve(&request.preset, ColourTransfer::Pq).expect("PQ target");
    assert_eq!(
        composing_renderer(Renderer::Vulkan, &request, &mixed, &sdr, true),
        (Renderer::Vulkan, None)
    );
    assert_eq!(
        composing_renderer(Renderer::OpenGlEs, &request, &mixed, &pq, true),
        (Renderer::Software, Some(SOFTWARE_HDR_DELIVERY))
    );
}
