use crate::compositor::Output;
use crate::model::{Clip, ClipKind, Generator, MediaKind, Project, Renderer, Us};
use crate::reference::timeline::selection::{TrackList, media_of, track_list};
use crate::render::output::active_sequence;
use crate::render::software::cover::{Cover, covers_at};
use crate::render::software::plan::{SourceNeed, need};
use crate::retime::blend_for_clip;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewRequest {
    pub project: Box<Project>,
}

impl PreviewRequest {
    pub fn supported(&self) -> bool {
        let project = &self.project;
        let Ok(sequence) = active_sequence(project) else {
            return false;
        };
        matches!(
            crate::render::renderer::effective(project.renderer).renderer,
            Renderer::Vulkan | Renderer::OpenGlEs
        ) && track_list(project, TrackList::VisibleVideo)
            .into_iter()
            .flat_map(|i| &sequence.tracks[i].clips)
            .all(|clip| supported_clip(project, clip))
    }
}

fn supported_clip(project: &Project, clip: &Clip) -> bool {
    match clip.kind {
        ClipKind::Media => media_of(project, clip)
            .is_some_and(|media| media.kind == MediaKind::Video && !blend_for_clip(clip)),
        ClipKind::Generator | ClipKind::Adjustment => true,
        ClipKind::Title | ClipKind::Caption => false,
    }
}

pub enum Input {
    Picture(SourceNeed),
    Generator(Generator),
    Backdrop,
}

pub struct Layer<'a> {
    pub clip: &'a Clip,
    pub input: Input,
}

pub struct FramePlan<'a> {
    pub output: Output,
    pub layers: Vec<Layer<'a>>,
    pub effects: bool,
}

impl FramePlan<'_> {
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
    for index in track_list(project, TrackList::VisibleVideo) {
        for cover in covers_at(project, &sequence.tracks[index], time_us)? {
            let (clip, input) = match cover {
                Cover::Adjustment(_) if !effects => continue,
                Cover::Adjustment(clip) => (clip, Input::Backdrop),
                Cover::Generator(clip, pattern) => (clip, Input::Generator(pattern)),
                Cover::Picture {
                    clip,
                    media,
                    source_us,
                } => (clip, Input::Picture(need(media, source_us, size, proxies))),
            };
            layers.push(Layer { clip, input });
        }
    }
    Ok(FramePlan {
        output: Output {
            width,
            height,
            time_us,
        },
        layers,
        effects,
    })
}
