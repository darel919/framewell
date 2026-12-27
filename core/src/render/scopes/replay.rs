use crate::compositor::Frame;
use crate::model::{Media, Project, TextStyle, Us};
#[cfg(target_os = "android")]
use crate::render::fault::{Intent, Session};
use crate::render::output::active_sequence;
use crate::render::software::plan::{SourceNeed, preview_size};
#[cfg(target_os = "android")]
use crate::render::software::render_delivery_observed;
use crate::render::software::{FrameSource, SourceFrame, frame_from_argb, render_frame_at};
use crate::render::sources::{Origin, Sources};
use crate::render::{Lut3d, parse_cube};

pub trait Titles {
    fn title(
        &self,
        style: &TextStyle,
        size: (usize, usize),
        scale: f32,
    ) -> Result<Vec<i32>, String>;
}

pub fn composite(
    project: &Project,
    time_us: Us,
    needs: &[SourceNeed],
    sources: &mut Sources,
    origin: &dyn Origin,
    titles: &dyn Titles,
) -> Result<Frame, String> {
    let pixels = sources.pixels(origin, needs)?;
    let frames = decode(needs, &pixels)?;
    let size = preview_size(active_sequence(project)?);
    let source = ReplaySource { frames, titles };
    render_frame_at(project, time_us, size, &source)
}

pub fn source_frame(
    need: &SourceNeed,
    sources: &mut Sources,
    origin: &dyn Origin,
) -> Result<Frame, String> {
    let pixels = sources.pixels(origin, [need])?;
    frame_from_argb(need.width, need.height, &pixels)
        .ok_or_else(|| format!("source {} has no picture", need.media_id))
}

#[cfg(target_os = "android")]
pub fn composite_frames(
    project: &Project,
    time_us: Us,
    size: (usize, usize),
    frames: Vec<SourceFrame>,
    signal: super::signal::Signal,
    titles: &dyn Titles,
) -> Result<Frame, String> {
    let source = ReplaySource { frames, titles };
    let mut session = Session::new(Intent::Diagnostic);
    let frame = render_delivery_observed(
        project,
        time_us,
        size,
        &source,
        &mut session,
        signal.transfer(),
    )?;
    if !session.ledger().substitutions().is_empty() {
        return Err("the CPU scope replay substituted a required stage".to_owned());
    }
    Ok(frame)
}

pub fn frame_rgb(frame: &Frame) -> Vec<[f32; 3]> {
    (0..frame.height())
        .flat_map(|y| (0..frame.width()).map(move |x| frame.pixel(x, y)))
        .map(|[red, green, blue, _]| [red, green, blue])
        .collect()
}

struct ReplaySource<'a> {
    frames: Vec<SourceFrame>,
    titles: &'a dyn Titles,
}

impl ReplaySource<'_> {
    fn picture(&self, media: &Media, source_time_us: Us, reversed: bool) -> Result<Frame, String> {
        self.frames
            .iter()
            .find(|(id, time, reverse, _)| {
                *id == media.id && *time == source_time_us && *reverse == reversed
            })
            .map(|(_, _, _, frame)| frame.clone())
            .ok_or_else(|| format!("no decoded frame for {} at {source_time_us} us", media.id))
    }
}

impl FrameSource for ReplaySource<'_> {
    fn frame(&self, media: &Media, source_us: Us) -> Result<Frame, String> {
        self.picture(media, source_us, false)
    }

    fn reversed_frame(&self, media: &Media, source_us: Us) -> Result<Frame, String> {
        self.picture(media, source_us, true)
    }

    fn text(
        &self,
        style: &TextStyle,
        size: (usize, usize),
        scale: f32,
    ) -> Result<Option<Frame>, String> {
        let pixels = self.titles.title(style, size, scale)?;
        frame_from_argb(size.0, size.1, &pixels)
            .map(Some)
            .ok_or_else(|| "the title has no picture".to_owned())
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("cannot read the LUT {path}: {error}"))?;
        parse_cube(&text).map_err(|error| error.to_string())
    }
}

fn decode(needs: &[SourceNeed], pixels: &[i32]) -> Result<Vec<SourceFrame>, String> {
    let expected: usize = needs.iter().map(|need| need.width * need.height).sum();
    if pixels.len() != expected {
        return Err(format!(
            "expected {expected} source pixels for the scope but received {}",
            pixels.len()
        ));
    }
    let mut offset = 0;
    needs
        .iter()
        .map(|need| {
            let count = need.width * need.height;
            let slice = pixels
                .get(offset..offset + count)
                .ok_or_else(|| "the source pixels are short".to_owned())?;
            offset += count;
            frame_from_argb(need.width, need.height, slice)
                .map(|frame| (need.media_id.clone(), need.source_us, need.reversed, frame))
                .ok_or_else(|| format!("source {} has no picture", need.media_id))
        })
        .collect()
}
