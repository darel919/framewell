use crate::compositor::Output;
use crate::model::{Clip, ClipKind, Generator, MediaKind, Project, Renderer, TextStyle, Us};
use crate::reference::timeline::selection::{TrackList, media_of, track_list};
use crate::render::mastering::preview_domain;
use crate::render::output::active_sequence;
use crate::render::software::cover::{Cover, covers_at, text_at};
use crate::render::software::plan::{SourceNeed, blended_need};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewRequest {
    pub project: Box<Project>,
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
        (!self.supported() || renderer == Renderer::Vulkan)
            && supports_software_composition(project)
    }
}

fn supports_software_composition(project: &Project) -> bool {
    let Ok(sequence) = active_sequence(project) else {
        return false;
    };
    track_list(project, TrackList::VisibleVideo)
        .into_iter()
        .filter_map(|index| sequence.tracks.get(index))
        .flat_map(|track| &track.clips)
        .filter(|clip| clip.enabled)
        .all(|clip| supported_clip(project, clip))
}

fn supported_clip(project: &Project, clip: &Clip) -> bool {
    match clip.kind {
        ClipKind::Media => media_of(project, clip)
            .is_some_and(|media| matches!(media.kind, MediaKind::Image | MediaKind::Video)),
        ClipKind::Generator | ClipKind::Adjustment => true,
        ClipKind::Title | ClipKind::Caption => clip.text.is_some(),
    }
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
        };

        assert!(!request.supported());
        assert!(request.supports_external_software());
    }
}
