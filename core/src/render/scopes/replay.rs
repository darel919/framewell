use crate::compositor::Frame;
use crate::model::{Clip, ColourSignal, Media, Project, TextStyle, Us};
use crate::render::fault::{Intent, Session};
use crate::render::output::active_sequence;
#[cfg(not(target_os = "android"))]
use crate::render::software::frame_from_argb;
use crate::render::software::plan::{SourceNeed, preview_size};
use crate::render::software::render_delivery_observed;
use crate::render::software::{FrameSource, SourceFrame};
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
    signal: super::signal::Signal,
) -> Result<Frame, String> {
    let frames = decode_sources(needs, sources, origin)?;
    let size = preview_size(active_sequence(project)?);
    composite_frames(project, time_us, size, frames, signal, titles)
}

pub fn source_frame(
    need: &SourceNeed,
    sources: &mut Sources,
    origin: &dyn Origin,
) -> Result<Frame, String> {
    #[cfg(target_os = "android")]
    {
        return sources
            .frames(origin, [need])?
            .pop()
            .ok_or_else(|| format!("source {} has no picture", need.media_id));
    }
    #[cfg(not(target_os = "android"))]
    {
        let pixels = sources.pixels(origin, [need])?;
        frame_from_argb(need.width, need.height, &pixels)
            .ok_or_else(|| format!("source {} has no picture", need.media_id))
    }
}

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
    fn picture(
        &self,
        media: &Media,
        source_time_us: Us,
        reversed: bool,
        signal: ColourSignal,
    ) -> Result<Frame, String> {
        self.frames
            .iter()
            .find(|(id, time, reverse, input, _)| {
                *id == media.id
                    && *time == source_time_us
                    && *reverse == reversed
                    && *input == signal
            })
            .map(|(_, _, _, _, frame)| frame.clone())
            .ok_or_else(|| format!("no decoded frame for {} at {source_time_us} us", media.id))
    }
}

impl FrameSource for ReplaySource<'_> {
    fn frame(&self, media: &Media, source_us: Us) -> Result<Frame, String> {
        self.picture(media, source_us, false, ColourSignal::default())
    }

    fn interpreted_frame(
        &self,
        media: &Media,
        clip: &Clip,
        source_us: Us,
    ) -> Result<Frame, String> {
        use crate::reference::timeline::source::{clip_source_choice, decoder_signal};
        let signal = if clip_source_choice(media, clip, false).is_proxy() {
            ColourSignal::default()
        } else {
            decoder_signal(media, clip)
        };
        self.picture(media, source_us, clip.reversed, signal)
    }

    fn reversed_frame(&self, media: &Media, source_us: Us) -> Result<Frame, String> {
        self.picture(media, source_us, true, ColourSignal::default())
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

#[cfg(target_os = "android")]
fn decode_sources(
    needs: &[SourceNeed],
    sources: &mut Sources,
    origin: &dyn Origin,
) -> Result<Vec<SourceFrame>, String> {
    let frames = sources.frames(origin, needs.iter())?;
    if frames.len() != needs.len() {
        return Err("The scope received an incomplete managed source set".into());
    }
    needs
        .iter()
        .zip(frames)
        .map(|(need, frame)| {
            Ok((
                need.media_id.clone(),
                need.source_us,
                need.reversed,
                need.signal,
                frame,
            ))
        })
        .collect()
}

#[cfg(not(target_os = "android"))]
fn decode_sources(
    needs: &[SourceNeed],
    sources: &mut Sources,
    origin: &dyn Origin,
) -> Result<Vec<SourceFrame>, String> {
    let pixels = sources.pixels(origin, needs)?;
    decode(needs, &pixels)
}

#[cfg(not(target_os = "android"))]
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
                .map(|frame| {
                    (
                        need.media_id.clone(),
                        need.source_us,
                        need.reversed,
                        need.signal,
                        frame,
                    )
                })
                .ok_or_else(|| format!("source {} has no picture", need.media_id))
        })
        .collect()
}
