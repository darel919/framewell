use super::hdr_display::local_hdr_transfer;
use super::hdr_display::{
    SequenceMaster, ViewerRequest, ViewerStatus, sequence_master, viewer_status,
};
use super::output::active_sequence;
use crate::model::{Media, MediaKind, Project, Renderer};
use crate::reference::timeline::selection::{TrackList, media_of, track_list};
use serde::{Deserialize, Serialize};

const CHOICES: [Renderer; 4] = [
    Renderer::Auto,
    Renderer::Vulkan,
    Renderer::OpenGlEs,
    Renderer::Software,
];

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Choice {
    renderer: Renderer,
    available: bool,
    reason: Option<&'static str>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Effective {
    pub renderer: Renderer,
    reason: Option<&'static str>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    #[serde(flatten)]
    pub effective: Effective,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewer: Option<ViewerStatus>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Failure {
    offers_switch: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RendererRequest {
    pub renderer: Renderer,
    pub native_video: Option<bool>,
    pub viewer: Option<Box<ViewerRequest>>,
    pub project: Option<Box<Project>>,
}

pub fn unavailable_reason(renderer: Renderer) -> Option<&'static str> {
    super::probe::reason(renderer)
}

fn choose(requested: Renderer, reason: impl Fn(Renderer) -> Option<&'static str>) -> Effective {
    let renderer = if requested.is_auto() {
        [Renderer::Vulkan, Renderer::OpenGlEs]
            .into_iter()
            .find(|&candidate| reason(candidate).is_none())
            .unwrap_or(Renderer::Software)
    } else {
        requested
    };
    Effective {
        renderer,
        reason: reason(renderer),
    }
}

pub fn choices() -> Vec<Choice> {
    CHOICES
        .into_iter()
        .map(|renderer| {
            let reason = unavailable_reason(renderer);
            Choice {
                renderer,
                available: reason.is_none(),
                reason: if renderer.is_auto() && effective(renderer).renderer == Renderer::Software
                {
                    Some("autoSoftware")
                } else {
                    reason
                },
            }
        })
        .collect()
}

pub fn effective(requested: Renderer) -> Effective {
    choose(requested, unavailable_reason)
}

pub fn for_project(requested: Renderer, project: &Project) -> Effective {
    let hdr_window = local_hdr_transfer(project).is_some();
    prefer_hdr_window(
        requested,
        effective(requested),
        hdr_window,
        super::probe::vulkan_hdr_window(),
        unavailable_reason,
    )
}

fn prefer_hdr_window(
    requested: Renderer,
    mut choice: Effective,
    hdr_window: bool,
    vulkan_hdr: bool,
    reason: impl Fn(Renderer) -> Option<&'static str>,
) -> Effective {
    if requested.is_auto()
        && hdr_window
        && !vulkan_hdr
        && choice.renderer == Renderer::Vulkan
        && reason(Renderer::OpenGlEs).is_none()
    {
        choice.renderer = Renderer::OpenGlEs;
        choice.reason = None;
    }
    choice
}

pub fn preview(request: RendererRequest) -> Preview {
    let project = request
        .project
        .as_deref()
        .or_else(|| request.viewer.as_deref().map(|viewer| &*viewer.project));
    let software_only = project.is_some_and(requires_blurred_background)
        || (request.native_video == Some(false) && project.is_some_and(needs_software));
    let explicit_gpu = matches!(request.renderer, Renderer::Vulkan | Renderer::OpenGlEs);
    let fallback = (software_only && explicit_gpu).then_some(SOFTWARE_REQUIRED);
    let effective = if software_only {
        effective(Renderer::Software)
    } else {
        let choice = compose(
            request.renderer,
            request.native_video != Some(false),
            unavailable_reason,
        );
        let hdr_window = project.is_some_and(|project| local_hdr_transfer(project).is_some());
        prefer_hdr_window(
            request.renderer,
            choice,
            hdr_window,
            super::probe::vulkan_hdr_window(),
            unavailable_reason,
        )
    };
    let viewer = request
        .viewer
        .map(|viewer| viewer_status(&viewer, effective.renderer));
    Preview {
        effective,
        fallback,
        viewer,
    }
}

const SOFTWARE_REQUIRED: &str = "softwareRequired";

fn needs_software(project: &Project) -> bool {
    crate::matting::has_visible(project)
        || crate::retime::has_reverse_picture(project)
        || requires_mastered_video(project)
        || super::hdr_display::has_hdr_contributor(project)
        || crate::playback::dissolve::requires_native_hold(project, None)
        || crate::reference::timeline::source::needs_native_interpretation(project)
        || requires_selected_video_track(project)
}

pub(crate) fn requires_blurred_background(project: &Project) -> bool {
    let Some(sequence) = project.sequence(&project.active_sequence_id) else {
        return false;
    };
    track_list(project, TrackList::VisibleVideo)
        .into_iter()
        .filter_map(|index| sequence.tracks.get(index))
        .flat_map(|track| &track.clips)
        .any(|clip| clip.enabled && clip.blurred_background)
}

fn requires_selected_video_track(project: &Project) -> bool {
    let Ok(sequence) = active_sequence(project) else {
        return false;
    };
    track_list(project, TrackList::VisibleVideo)
        .into_iter()
        .filter_map(|index| sequence.tracks.get(index))
        .flat_map(|track| &track.clips)
        .filter(|clip| clip.enabled)
        .any(|clip| {
            media_of(project, clip).is_some_and(|media| {
                if media.kind != crate::model::MediaKind::Video {
                    return false;
                }
                let first = media
                    .video_tracks
                    .iter()
                    .find(|track| track.mime.starts_with("video/"))
                    .map(|track| track.index);
                media.selected_video_track_index != first
            })
        })
}

fn requires_mastered_video(project: &Project) -> bool {
    matches!(
        sequence_master(project),
        SequenceMaster::Pq | SequenceMaster::Hlg
    )
}

fn compose(
    requested: Renderer,
    native_video: bool,
    reason: impl Fn(Renderer) -> Option<&'static str>,
) -> Effective {
    let mut choice = choose(requested, &reason);
    if native_video || choice.renderer != Renderer::Vulkan || choice.reason.is_some() {
        return choice;
    }
    if !requested.is_auto() {
        choice.reason = Some("unsupportedComposition");
    } else if reason(Renderer::OpenGlEs).is_none() {
        choice.renderer = Renderer::OpenGlEs;
    }
    choice
}

pub fn failure(failed: Renderer) -> Failure {
    Failure {
        offers_switch: failed != Renderer::Software,
    }
}

pub fn media3_source_track_available(media: &Media) -> bool {
    if media.kind != MediaKind::Video {
        return true;
    }
    let Some(selected) = media.selected_video_track_index else {
        return false;
    };
    if !media
        .video_tracks
        .iter()
        .any(|track| track.index == selected && track.mime.starts_with("video/"))
    {
        return false;
    }
    if media.proxy_path.is_some() {
        return true;
    }
    media
        .video_tracks
        .iter()
        .find(|track| track.mime.starts_with("video/"))
        .is_some_and(|track| track.index == selected)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Clip, ClipKind, Track, TrackKind};

    #[test]
    fn a_blurred_background_forces_software_even_with_native_video() {
        let mut project = Project::default();
        project.sequences[0].tracks.push(Track {
            id: "video".into(),
            kind: TrackKind::Video,
            clips: vec![Clip {
                id: "visual".into(),
                kind: ClipKind::Generator,
                blurred_background: true,
                ..Clip::default()
            }],
            ..Track::default()
        });
        let preview = preview(RendererRequest {
            renderer: Renderer::OpenGlEs,
            native_video: Some(true),
            viewer: None,
            project: Some(Box::new(project)),
        });

        assert_eq!(preview.effective.renderer, Renderer::Software);
        assert_eq!(preview.fallback, Some(SOFTWARE_REQUIRED));
    }
}

#[cfg(test)]
#[test]
fn auto_uses_only_passing_probes_and_never_overrides_an_explicit_choice() {
    use Renderer::*;
    assert_eq!(choose(Auto, |_| None).renderer, Vulkan);
    let skip_vulkan = |r| (r == Vulkan).then_some("probeCrash");
    assert_eq!(choose(Auto, skip_vulkan).renderer, OpenGlEs);
    let explicit = choose(Vulkan, skip_vulkan);
    assert_eq!(explicit.renderer, Vulkan);
    assert_eq!(explicit.reason, Some("probeCrash"));
    let neither = |r| matches!(r, Vulkan | OpenGlEs).then_some("probeFailed");
    assert_eq!(choose(Auto, neither).renderer, Software);
}

#[cfg(test)]
#[test]
fn auto_moves_a_composition_vulkan_cannot_draw_to_opengl() {
    use Renderer::*;
    assert_eq!(compose(Auto, false, |_| None).renderer, OpenGlEs);
    assert_eq!(compose(Auto, false, |_| None).reason, None);
    assert_eq!(compose(Auto, true, |_| None).renderer, Vulkan);
    let explicit = compose(Vulkan, false, |_| None);
    assert_eq!(explicit.reason, Some("unsupportedComposition"));
}

#[cfg(test)]
#[test]
fn auto_keeps_a_passing_renderer_instead_of_reporting_an_unsupported_composition() {
    use Renderer::*;
    let no_opengl = |r| (r == OpenGlEs).then_some("probeFailed");
    let chosen = compose(Auto, false, no_opengl);
    assert_eq!((chosen.renderer, chosen.reason), (Vulkan, None));
    let explicit = compose(OpenGlEs, false, no_opengl);
    assert_eq!(
        (explicit.renderer, explicit.reason),
        (OpenGlEs, Some("probeFailed"))
    );
}

#[cfg(test)]
#[test]
fn auto_takes_the_renderer_that_can_show_hdr_on_the_local_screen() {
    use Renderer::*;
    let pick = |requested, hdr, vulkan_hdr| {
        prefer_hdr_window(
            requested,
            choose(requested, |_| None),
            hdr,
            vulkan_hdr,
            |_| None,
        )
        .renderer
    };
    assert_eq!(pick(Auto, true, false), OpenGlEs);
    assert_eq!(pick(Auto, true, true), Vulkan);
    assert_eq!(pick(Auto, false, false), Vulkan);
    assert_eq!(pick(Vulkan, true, false), Vulkan);
}

#[cfg(test)]
#[test]
fn media3_source_viewer_accepts_only_the_selected_first_video_track() {
    use crate::model::{Media, MediaKind, VideoTrack};
    let source = Media {
        kind: MediaKind::Video,
        video_tracks: vec![
            VideoTrack {
                index: 1,
                mime: "video/avc".into(),
                ..VideoTrack::default()
            },
            VideoTrack {
                index: 4,
                mime: "video/hevc".into(),
                ..VideoTrack::default()
            },
        ],
        selected_video_track_index: Some(1),
        ..Media::default()
    };
    assert!(media3_source_track_available(&source));
    assert!(!media3_source_track_available(&Media {
        selected_video_track_index: Some(4),
        ..source.clone()
    }));
    assert!(media3_source_track_available(&Media {
        selected_video_track_index: Some(4),
        proxy_path: Some("verified-proxy.mp4".into()),
        ..source.clone()
    }));
    assert!(!media3_source_track_available(&Media {
        selected_video_track_index: None,
        proxy_path: Some("stale-proxy.mp4".into()),
        ..source
    }));
}

#[cfg(test)]
mod media3_graphics_white_tests {
    use super::*;
    use serde_json::{Value, json};

    fn pq_project(policy: Value) -> Project {
        serde_json::from_value(json!({
            "activeSequenceId": "main",
            "media": [{
                "id": "m", "kind": "video", "uri": "m.mp4", "durationUs": 1_000_000,
                "width": 64, "height": 64,
                "colour": {"standard": "BT2020", "transfer": "PQ"},
            }],
            "sequences": [{
                "id": "main", "width": 64, "height": 64, "colourPolicy": policy,
                "tracks": [{"id": "v", "kind": "video", "clips": [{
                    "id": "c", "mediaId": "m", "startUs": 0, "durationUs": 1_000_000,
                }]}],
            }],
        }))
        .expect("test project")
    }

    #[test]
    fn managed_hdr_preview_uses_software_when_the_native_gpu_route_is_unavailable() {
        for policy in [
            json!({"intent": "pq"}),
            json!({"intent": "pq", "version": 2, "graphicsWhiteNits": 300}),
        ] {
            let choice = preview(RendererRequest {
                renderer: Renderer::OpenGlEs,
                native_video: Some(false),
                project: Some(Box::new(pq_project(policy))),
                viewer: None,
            });
            assert_eq!(choice.effective.renderer, Renderer::Software);
            assert_eq!(choice.fallback, Some("softwareRequired"));
        }
    }

    #[test]
    fn an_hdr_contributor_uses_software_when_the_native_preview_is_unavailable() {
        let choice = preview(RendererRequest {
            renderer: Renderer::OpenGlEs,
            native_video: Some(false),
            project: Some(Box::new(pq_project(json!({"intent": "rec709"})))),
            viewer: None,
        });
        assert_eq!(choice.effective.renderer, Renderer::Software);
        assert_eq!(choice.fallback, Some(SOFTWARE_REQUIRED));
    }

    #[test]
    fn auto_moves_to_software_without_a_fallback_notice() {
        let choice = preview(RendererRequest {
            renderer: Renderer::Auto,
            native_video: Some(false),
            project: Some(Box::new(pq_project(json!({"intent": "pq"})))),
            viewer: None,
        });
        assert_eq!(choice.effective.renderer, Renderer::Software);
        assert_eq!(choice.fallback, None);
    }
}
