use crate::compositor::Output;
use crate::model::{Clip, ClipKind, Generator, MediaKind, Project, Renderer, TextStyle, Us};
use crate::reference::timeline::selection::{TrackList, media_of, track_list};
use crate::render::mastering::preview_domain;
use crate::render::output::active_sequence;
use crate::render::software::cover::{Cover, covers_at, text_at};
use crate::render::software::plan::{SourceNeed, blended_need};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewRequest {
    pub project: Box<Project>,
    #[serde(default)]
    pub force_full_effects: bool,
}

impl PreviewRequest {
    pub fn supported(&self) -> bool {
        let project = &self.project;
        !crate::matting::has_visible(project)
            && !crate::render::renderer::requires_blurred_background(project)
            && matches!(
                crate::render::renderer::for_project(project.renderer, project).renderer,
                Renderer::Vulkan | Renderer::OpenGlEs
            )
            && supports_software_composition(project)
    }

    pub fn supports_external_software(&self) -> bool {
        let project = &self.project;
        let renderer = crate::render::renderer::for_project(project.renderer, project).renderer;
        (self.force_full_effects || !self.supported() || renderer == Renderer::Vulkan)
            && supports_software_composition(project)
    }

    pub fn external_software_decision(&self) -> ExternalSoftwareDecision {
        let supported = self.supports_external_software();
        let reason = if supported {
            None
        } else {
            software_composition_reason(&self.project)
        };
        ExternalSoftwareDecision { supported, reason }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalSoftwareDecision {
    pub supported: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<&'static str>,
}

fn supports_software_composition(project: &Project) -> bool {
    software_composition_reason(project).is_none()
}

fn software_composition_reason(project: &Project) -> Option<&'static str> {
    let Ok(sequence) = active_sequence(project) else {
        return Some("missingSequence");
    };
    for clip in track_list(project, TrackList::VisibleVideo)
        .into_iter()
        .filter_map(|index| sequence.tracks.get(index))
        .flat_map(|track| &track.clips)
        .filter(|clip| clip.enabled)
    {
        let reason = match clip.kind {
            ClipKind::Media => match media_of(project, clip) {
                None => Some("missingMedia"),
                Some(media) if !matches!(media.kind, MediaKind::Image | MediaKind::Video) => {
                    Some("unsupportedMedia")
                }
                Some(_) => None,
            },
            ClipKind::Title | ClipKind::Caption if clip.text.is_none() => Some("missingText"),
            ClipKind::Generator | ClipKind::Adjustment | ClipKind::Title | ClipKind::Caption => {
                None
            }
        };
        if reason.is_some() {
            return reason;
        }
    }
    None
}

pub enum Input {
    Picture(SourceNeed),
    Generator(Generator),
    Text { scale: f32, pixels: Vec<i32> },
    Backdrop,
}

pub struct Layer<'a> {
    pub clip: &'a Clip,
    pub input: Input,
}

pub struct FramePlan<'a> {
    pub output: Output,
    pub layers: Vec<Layer<'a>>,
    pub required: Vec<&'a Clip>,
    pub effects: bool,
}

impl FramePlan<'_> {
    #[cfg(target_os = "android")]
    pub fn surface_decode_need(&self) -> Option<&SourceNeed> {
        let [layer] = self.layers.as_slice() else {
            return None;
        };
        match &layer.input {
            Input::Picture(need)
                if need.signal == Default::default()
                    && crate::render::surface_policy::use_surface(
                        true,
                        need.still,
                        need.reversed,
                        need.blend.is_some(),
                    ) =>
            {
                Some(need)
            }
            _ => None,
        }
    }

    pub fn rasterize_text(
        &mut self,
        mut render: impl FnMut(&TextStyle, (usize, usize), f32) -> Result<Vec<i32>, String>,
    ) -> Result<(), String> {
        let size = (self.output.width, self.output.height);
        for layer in &mut self.layers {
            if let Input::Text { scale, pixels } = &mut layer.input {
                let style = layer.clip.text.as_ref().ok_or("Missing text style")?;
                *pixels = render(style, size, *scale)?;
                if pixels.len() != size.0 * size.1 {
                    return Err("The text raster has the wrong dimensions".into());
                }
            }
        }
        Ok(())
    }

    pub fn sources(&self) -> impl Iterator<Item = &SourceNeed> {
        self.layers.iter().filter_map(|layer| match &layer.input {
            Input::Picture(need) => Some(need),
            _ => None,
        })
    }
}

pub fn frame_plan(
    project: &Project,
    time_us: Us,
    size: (usize, usize),
    proxies: bool,
    effects: bool,
) -> Result<FramePlan<'_>, String> {
    let sequence = active_sequence(project)?;
    let (width, height) = size;
    if width == 0 || height == 0 || width.checked_mul(height).is_none() {
        return Err("Invalid preview size".into());
    }
    let mut layers = Vec::new();
    let mut required = Vec::new();
    for index in track_list(project, TrackList::VisibleVideo) {
        let track = &sequence.tracks[index];
        for cover in covers_at(project, track, time_us)? {
            required.push(match &cover {
                Cover::Adjustment(clip)
                | Cover::Generator(clip, _)
                | Cover::Picture { clip, .. } => *clip,
            });
            let (clip, input) = match cover {
                Cover::Adjustment(_) if !effects => continue,
                Cover::Adjustment(clip) => (clip, Input::Backdrop),
                Cover::Generator(clip, pattern) => (clip, Input::Generator(pattern)),
                Cover::Picture {
                    clip,
                    media,
                    source_us,
                    blend,
                } => {
                    let need = blended_need(media, clip, source_us, blend, size, proxies);
                    (clip, Input::Picture(need))
                }
            };
            if clip.blurred_background {
                return Err("Blurred backgrounds use the shared Software compositor.".into());
            }
            if clip.background_matte.is_some() {
                return Err("Background matting uses the shared Software compositor.".into());
            }
            layers.push(Layer { clip, input });
        }
        let scale = height as f32 / sequence.height.max(1) as f32;
        for clip in text_at(track, time_us) {
            required.push(clip);
            let input = Input::Text {
                scale,
                pixels: Vec::new(),
            };
            layers.push(Layer { clip, input });
        }
    }
    Ok(FramePlan {
        output: Output {
            width,
            height,
            time_us,
            domain: preview_domain(project),
            graphics_white_nits: sequence.colour_policy.graphics_white_nits(),
        },
        layers,
        required,
        effects,
    })
}

#[cfg(test)]
mod tests {
    use super::PreviewRequest;
    use crate::model::{Clip, ClipKind, Project, Track, TrackKind};

    #[test]
    fn blurred_background_disables_the_native_preview_plan_and_keeps_software_available() {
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
        let request = PreviewRequest {
            project: Box::new(project),
            force_full_effects: false,
        };

        assert!(!request.supported());
        assert!(request.supports_external_software());
        assert!(request.external_software_decision().supported);
        assert_eq!(request.external_software_decision().reason, None);
    }

    #[test]
    fn an_unsupported_source_has_a_specific_external_program_reason() {
        let mut project = Project::default();
        project.sequences[0].tracks.push(Track {
            id: "video".into(),
            kind: TrackKind::Video,
            clips: vec![Clip {
                id: "missing-source".into(),
                ..Clip::default()
            }],
            ..Track::default()
        });
        let request = PreviewRequest {
            project: Box::new(project),
            force_full_effects: false,
        };

        let decision = request.external_software_decision();
        assert!(!decision.supported);
        assert_eq!(decision.reason, Some("missingMedia"));
    }

    #[test]
    fn an_external_program_can_force_the_full_software_graph() {
        let request = PreviewRequest {
            project: Box::new(Project::default()),
            force_full_effects: true,
        };

        let decision = request.external_software_decision();
        assert!(decision.supported);
        assert_eq!(decision.reason, None);
    }
}
