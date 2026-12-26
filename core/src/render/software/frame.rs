use super::cover::{Cover, covers_at, text_at};
use super::source::FrameSource;
use crate::compositor::{
    ActiveTransition, Frame, Layer, Output, blend_pair, compose_onto, progress_at,
};
use crate::model::{Clip, Media, Project, Us};
use crate::reference::timeline::selection::{TrackList, track_list};
use crate::render::Lut3d;
use crate::render::grain::GrainAtlas;
use crate::render::output::active_sequence;
use crate::retime::TimedBlend;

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
        let track = &sequence.tracks[index];
        for cover in covers_at(project, track, output.time_us)? {
            frame = draw_cover(cover, output, source, &frame)?;
        }
        let scale = height as f32 / sequence.height.max(1) as f32;
        for clip in text_at(track, time_us) {
            let Some(style) = clip.text.as_ref() else {
                continue;
            };
            if let Some(text) = source.text(style, (width, height), scale)? {
                let lut = clip_lut(clip, source)?;
                let layer = layer_for(&text, clip, lut.as_ref(), time_us);
                frame = compose_onto(&frame, &[layer], output, GrainAtlas::shared());
            }
        }
    }
    Ok(frame.flattened_onto_black())
}

fn draw_cover(
    cover: Cover<'_>,
    output: Output,
    source: &dyn FrameSource,
    backdrop: &Frame,
) -> Result<Frame, String> {
    let (clip, picture) = match cover {
        Cover::Adjustment(clip) => (clip, None),
        Cover::Generator(clip, pattern) => (clip, Some(generated(pattern, output)?)),
        Cover::Picture {
            clip,
            media,
            source_us,
            blend,
        } => (clip, Some(picture(media, source_us, blend, source)?)),
    };
    let lut = clip_lut(clip, source)?;
    let layer = layer_for(
        picture.as_ref().unwrap_or(backdrop),
        clip,
        lut.as_ref(),
        output.time_us,
    );
    Ok(compose_onto(
        backdrop,
        &[layer],
        output,
        GrainAtlas::shared(),
    ))
}

fn picture(
    media: &Media,
    source_us: Us,
    blend: Option<TimedBlend>,
    source: &dyn FrameSource,
) -> Result<Frame, String> {
    let frame = match blend {
        Some(blend) => blended(media, blend, source)?,
        None => source.frame(media, source_us)?,
    };
    let colour = frame.colour().or(media.colour);
    Ok(frame.with_colour(colour))
}

fn blended(media: &Media, blend: TimedBlend, source: &dyn FrameSource) -> Result<Frame, String> {
    let lower = source.frame(media, blend.lower_us)?;
    let upper = source.frame(media, blend.upper_us)?;
    let key = format!("{}|{}|{}", media.id, blend.lower_us, blend.upper_us);
    blend_pair(&key, &lower, &upper, blend.weight)
}

fn generated(pattern: crate::model::Generator, output: Output) -> Result<Frame, String> {
    let pixels =
        crate::reference::generator::image(&pattern, output.width as i32, output.height as i32);
    let pixels: Vec<i32> = pixels.into_iter().map(|pixel| pixel as i32).collect();
    super::frame_from_argb(output.width, output.height, &pixels)
        .ok_or_else(|| "Generator produced no picture".into())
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
