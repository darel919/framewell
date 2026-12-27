use super::frame::render_preview_at;
use super::plan::preview_size;
use super::source::FrameSource;
use crate::compositor::Frame;
use crate::edit::{Command, TimelineEdit, apply};
use crate::model::{ColourIntent, Project, Sequence, Us};
use crate::render::output::active_sequence;
use serde::Deserialize;

const MAX_OUTPUT_PIXELS: usize = 1920 * 540;
const WHITE_CODE: u32 = 255;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ComparisonMode {
    SideBySide,
    Wipe,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComparisonRequest {
    pub intent: ColourIntent,
    pub mode: ComparisonMode,
    pub divider: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Comparison {
    pub frame: Frame,
    pub picture_pixels: usize,
    pub changed_pixels: usize,
    pub before_clipped: usize,
    pub after_clipped: usize,
}

pub fn proposed_master(project: &Project, intent: ColourIntent) -> Result<Project, String> {
    let mut proposed = project.clone();
    let edit = TimelineEdit::SetSequenceMaster { intent };
    apply(
        &mut proposed,
        Command::timeline(project.active_sequence_id.clone(), edit),
    )
    .map_err(|error| error.to_string())?;
    Ok(proposed)
}

pub fn comparison_size(sequence: &Sequence) -> (usize, usize) {
    let (width, height) = preview_size(sequence);
    let output = 2 * width * height;
    if output <= MAX_OUTPUT_PIXELS {
        return (width, height);
    }
    let scale = (MAX_OUTPUT_PIXELS as f64 / output as f64).sqrt();
    (shrink(width, scale), shrink(height, scale))
}

fn shrink(length: usize, scale: f64) -> usize {
    ((length as f64 * scale) as usize).max(1)
}

pub fn compare_master_change(
    current: &Project,
    proposed: &Project,
    time_us: Us,
    before_source: &dyn FrameSource,
    after_source: &dyn FrameSource,
    request: &ComparisonRequest,
) -> Result<Comparison, String> {
    let size = comparison_size(active_sequence(current)?);
    let before = render_preview_at(current, time_us, size, before_source)?;
    let after = render_preview_at(proposed, time_us, size, after_source)?;
    Ok(Comparison {
        frame: compose(&before, &after, request.mode, request.divider)?,
        picture_pixels: before.width() * before.height(),
        changed_pixels: changed_pixels(&before, &after),
        before_clipped: at_output_white(&before),
        after_clipped: at_output_white(&after),
    })
}

pub fn compose(
    before: &Frame,
    after: &Frame,
    mode: ComparisonMode,
    divider: f32,
) -> Result<Frame, String> {
    if before.width() != after.width() || before.height() != after.height() {
        return Err("the before and after pictures differ in size".to_owned());
    }
    let (width, height) = (before.width(), before.height());
    Ok(match mode {
        ComparisonMode::SideBySide => Frame::from_fn(2 * width, height, |x, y| {
            if x < width {
                before.pixel(x, y)
            } else {
                after.pixel(x - width, y)
            }
        }),
        ComparisonMode::Wipe => {
            let cut = (divider.clamp(0.0, 1.0) * width as f32).round() as usize;
            Frame::from_fn(width, height, |x, y| {
                if x < cut {
                    before.pixel(x, y)
                } else {
                    after.pixel(x, y)
                }
            })
        }
    })
}

fn pixels(frame: &Frame) -> impl Iterator<Item = [f32; 4]> + '_ {
    (0..frame.height()).flat_map(move |y| (0..frame.width()).map(move |x| frame.pixel(x, y)))
}

fn changed_pixels(before: &Frame, after: &Frame) -> usize {
    pixels(before)
        .zip(pixels(after))
        .filter(|(a, b)| (0..3).any(|channel| code(a[channel]) != code(b[channel])))
        .count()
}

fn at_output_white(frame: &Frame) -> usize {
    pixels(frame)
        .filter(|pixel| {
            pixel[..3]
                .iter()
                .any(|&channel| code(channel) == WHITE_CODE)
        })
        .count()
}

fn code(value: f32) -> u32 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u32
}

#[cfg(target_os = "android")]
pub(crate) fn comparison_pixels(
    current: &Project,
    request: &ComparisonRequest,
    time_us: Us,
    sources: &mut crate::render::sources::Sources,
    origin: &dyn crate::render::sources::Origin,
    text: &super::decoded::TextRaster<'_>,
) -> Result<Vec<i32>, String> {
    let proposed = proposed_master(current, request.intent)?;
    let size = comparison_size(active_sequence(current)?);
    let before = super::preview::viewer_source(current, time_us, size, sources, origin, text)?;
    let after = super::preview::viewer_source(&proposed, time_us, size, sources, origin, text)?;
    let comparison = compare_master_change(current, &proposed, time_us, &before, &after, request)?;
    let mut values = vec![
        comparison.frame.width() as i32,
        comparison.frame.height() as i32,
        comparison.picture_pixels as i32,
        comparison.changed_pixels as i32,
        comparison.before_clipped as i32,
        comparison.after_clipped as i32,
    ];
    values.extend(super::argb::argb_from_frame(&comparison.frame));
    Ok(values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn side_by_side_places_before_then_after_and_wipe_splits_at_the_divider() {
        let before = Frame::from_fn(4, 1, |_, _| [1.0, 0.0, 0.0, 1.0]);
        let after = Frame::from_fn(4, 1, |_, _| [0.0, 0.0, 1.0, 1.0]);
        let side = compose(&before, &after, ComparisonMode::SideBySide, 0.5).expect("side");
        assert_eq!((side.width(), side.height()), (8, 1));
        assert_eq!(side.pixel(3, 0), [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(side.pixel(4, 0), [0.0, 0.0, 1.0, 1.0]);
        let wipe = compose(&before, &after, ComparisonMode::Wipe, 0.5).expect("wipe");
        assert_eq!((wipe.width(), wipe.height()), (4, 1));
        assert_eq!(wipe.pixel(1, 0), [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(wipe.pixel(2, 0), [0.0, 0.0, 1.0, 1.0]);
    }

    #[test]
    fn mismatched_pictures_are_an_error_not_a_panic() {
        let small = Frame::from_fn(2, 1, |_, _| [0.0; 4]);
        let large = Frame::from_fn(4, 1, |_, _| [0.0; 4]);
        assert!(compose(&small, &large, ComparisonMode::Wipe, 0.5).is_err());
    }
}
