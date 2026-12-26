use super::cover::{Cover, cover_at};
use super::source::FrameSource;
use crate::compositor::{ActiveTransition, Frame, Layer, Output, compose_onto, progress_at};
use crate::model::{Clip, Project, Track, Us};
use crate::reference::timeline::selection::{TrackList, track_list};
use crate::render::Lut3d;
use crate::render::grain::GrainAtlas;
use crate::render::output::active_sequence;
use std::sync::OnceLock;

pub fn render_frame(
    project: &Project,
    time_us: Us,
    source: &dyn FrameSource,
) -> Result<Frame, String> {
    let sequence = active_sequence(project)?;
    let size = (sequence.width as usize, sequence.height as usize);
    render_frame_at(project, time_us, size, source)
}

pub fn render_frame_at(
    project: &Project,
    time_us: Us,
    (width, height): (usize, usize),
    source: &dyn FrameSource,
) -> Result<Frame, String> {
    let sequence = active_sequence(project)?;
    if width == 0 || height == 0 {
        return Err("the output has no picture size".to_string());
    }
    let output = Output {
        width,
        height,
        time_us,
    };
    let mut frame = Frame::from_fn(width, height, |_, _| [0.0; 4]);
    for index in track_list(project, TrackList::VisibleVideo) {
        if let Some(next) = draw_track(project, &sequence.tracks[index], output, source, &frame)? {
            frame = next;
        }
    }
    Ok(frame.flattened_onto_black())
}

fn draw_track(
    project: &Project,
    track: &Track,
    output: Output,
    source: &dyn FrameSource,
    backdrop: &Frame,
) -> Result<Option<Frame>, String> {
    let Some(cover) = cover_at(project, track, output.time_us)? else {
        return Ok(None);
    };
    let composed = match cover {
        Cover::Adjustment(clip) => {
            let lut = clip_lut(clip, source)?;
            let layer = layer_for(backdrop, clip, lut.as_ref(), output.time_us);
            compose_onto(backdrop, &[layer], output, atlas())
        }
        Cover::Picture {
            clip,
            media,
            source_us,
        } => {
            let picture = source.frame(media, source_us)?.with_colour(media.colour);
            let lut = clip_lut(clip, source)?;
            let layer = layer_for(&picture, clip, lut.as_ref(), output.time_us);
            compose_onto(backdrop, &[layer], output, atlas())
        }
    };
    Ok(Some(composed))
}

fn clip_lut(clip: &Clip, source: &dyn FrameSource) -> Result<Option<Lut3d>, String> {
    clip.lut_path
        .as_deref()
        .map(|path| source.lut(path))
        .transpose()
}

fn layer_for<'a>(
    source: &'a Frame,
    clip: &'a Clip,
    lut: Option<&'a Lut3d>,
    time_us: Us,
) -> Layer<'a> {
    Layer {
        source,
        clip,
        lut,
        transition: incoming(clip, time_us),
    }
}

fn incoming(clip: &Clip, time_us: Us) -> Option<ActiveTransition> {
    clip.transition_in
        .as_ref()
        .map(|transition| ActiveTransition {
            kind: transition.kind,
            progress: progress_at(Some(transition.duration_us), time_us - clip.start_us),
        })
}

fn atlas() -> &'static GrainAtlas {
    static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
    ATLAS.get_or_init(GrainAtlas::generate)
}
