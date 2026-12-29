use super::cover::{Cover, covers_at, text_at};
use super::observe::record_layer;
use super::source::FrameSource;
use crate::color::master::{encode_composite, preview_composite};
use crate::compositor::{
    ActiveTransition, Domain, Frame, Gamut, InputWarnings, Layer, Output, blend_pair,
    compose_for_diagnostics, compose_onto_reporting, progress_at,
};
use crate::model::{Clip, ColourTransfer, Media, MediaKind, Project, Us};
use crate::reference::timeline::selection::{TrackList, track_list};
use crate::render::Lut3d;
use crate::render::fault::{Intent, Session};
use crate::render::grain::GrainAtlas;
use crate::render::mastering::{delivery_domain, preview_domain};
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
    size: (usize, usize),
    source: &dyn FrameSource,
) -> Result<Frame, String> {
    render_checked(
        project,
        time_us,
        size,
        source,
        Intent::Diagnostic,
        preview_domain(project),
    )
}

pub fn render_frame_observed(
    project: &Project,
    time_us: Us,
    size: (usize, usize),
    source: &dyn FrameSource,
    session: &mut Session,
) -> Result<Frame, String> {
    let domain = preview_domain(project);
    let composite = composite_observed(project, time_us, size, source, session, domain, None)?;
    Ok(encode_preview(composite, domain))
}

pub fn render_delivery_observed(
    project: &Project,
    time_us: Us,
    size: (usize, usize),
    source: &dyn FrameSource,
    session: &mut Session,
    transfer: ColourTransfer,
) -> Result<Frame, String> {
    let domain = delivery_domain(project);
    let composite = composite_observed(project, time_us, size, source, session, domain, None)?;
    match domain {
        Domain::Display => Ok(composite),
        Domain::Mastered(master) => Ok(encode_frame(&composite, |rgb| {
            encode_composite(master, transfer, rgb)
        })),
    }
}

pub fn render_preview_at(
    project: &Project,
    time_us: Us,
    size: (usize, usize),
    source: &dyn FrameSource,
) -> Result<Frame, String> {
    render_checked(
        project,
        time_us,
        size,
        source,
        Intent::Interactive,
        preview_domain(project),
    )
}

#[cfg(target_os = "android")]
pub(super) fn preview_composite_with_status(
    project: &Project,
    time_us: Us,
    size: (usize, usize),
    source: &dyn FrameSource,
) -> Result<(Frame, Domain, Degraded), String> {
    let domain = preview_domain(project);
    let (composite, degraded) = degradable_composite(project, time_us, size, source, domain)?;
    Ok((composite, domain, degraded))
}

#[cfg(target_os = "android")]
fn degradable_composite(
    project: &Project,
    time_us: Us,
    size: (usize, usize),
    source: &dyn FrameSource,
    domain: Domain,
) -> Result<(Frame, Degraded), String> {
    let mut session = Session::new(Intent::Interactive);
    let composite = composite_observed(project, time_us, size, source, &mut session, domain, None)?;
    Ok((composite, Degraded::of(&session)))
}

fn render_checked(
    project: &Project,
    time_us: Us,
    size: (usize, usize),
    source: &dyn FrameSource,
    intent: Intent,
    domain: Domain,
) -> Result<Frame, String> {
    let composite = checked_composite(project, time_us, size, source, intent, domain)?;
    Ok(encode_preview(composite, domain))
}

fn checked_composite(
    project: &Project,
    time_us: Us,
    size: (usize, usize),
    source: &dyn FrameSource,
    intent: Intent,
    domain: Domain,
) -> Result<Frame, String> {
    let mut session = Session::new(intent);
    let composite = composite_observed(project, time_us, size, source, &mut session, domain, None)?;
    require_complete(&session)?;
    Ok(composite)
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Degraded {
    pub matte: bool,
    pub grade: bool,
}

impl Degraded {
    #[cfg(any(target_os = "android", test))]
    fn of(session: &Session) -> Self {
        session
            .ledger()
            .substitutions()
            .iter()
            .fold(Self::default(), |degraded, fault| {
                if fault.stage == crate::matting::STAGE {
                    Self {
                        matte: true,
                        ..degraded
                    }
                } else {
                    Self {
                        grade: true,
                        ..degraded
                    }
                }
            })
    }
}

pub(super) fn encode_preview(composite: Frame, domain: Domain) -> Frame {
    match domain {
        Domain::Display => composite,
        Domain::Mastered(master) => encode_frame(&composite, |rgb| preview_composite(master, rgb)),
    }
}

fn require_complete(session: &Session) -> Result<(), String> {
    let failures = session
        .ledger()
        .substitutions()
        .iter()
        .filter(|fault| {
            session.intent() != Intent::Interactive || fault.stage != crate::matting::STAGE
        })
        .map(|fault| {
            format!(
                "{} on clip {}: {}",
                fault.stage,
                fault.clip_id,
                fault.reason.code()
            )
        })
        .collect::<Vec<_>>();
    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!("softwareStagesIncomplete: {}", failures.join("; ")))
    }
}

fn encode_frame(composite: &Frame, encode: impl Fn([f64; 3]) -> [f32; 3]) -> Frame {
    Frame::from_fn(composite.width(), composite.height(), |x, y| {
        let [red, green, blue, alpha] = composite.pixel(x, y);
        let code = encode([red, green, blue].map(|value| f64::from(value) * f64::from(alpha)));
        [code[0], code[1], code[2], 1.0]
    })
}

pub(super) fn composite_observed(
    project: &Project,
    time_us: Us,
    (width, height): (usize, usize),
    source: &dyn FrameSource,
    session: &mut Session,
    domain: Domain,
    mut warnings: Option<&mut [InputWarnings]>,
) -> Result<Frame, String> {
    let sequence = active_sequence(project)?;
    if width == 0 || height == 0 {
        return Err("the output has no picture size".to_string());
    }
    let output = Output {
        width,
        height,
        time_us,
        domain,
        graphics_white_nits: sequence.colour_policy.graphics_white_nits(),
    };
    let mut frame = Frame::from_fn(width, height, |_, _| [0.0; 4]);
    for index in track_list(project, TrackList::VisibleVideo) {
        let track = &sequence.tracks[index];
        for cover in covers_at(project, track, output.time_us)? {
            frame = draw_cover(
                cover,
                output,
                source,
                &frame,
                session,
                warnings.as_deref_mut(),
            )?;
        }
        let scale = height as f32 / sequence.height.max(1) as f32;
        for clip in text_at(track, time_us) {
            let Some(style) = clip.text.as_ref() else {
                continue;
            };
            if let Some(text) = source.text(style, (width, height), scale)? {
                let lut = clip_lut(clip, source)?;
                let layer = layer_for(&text, clip, lut.as_ref(), time_us);
                let (next, applied) = draw_layer(&frame, layer, output, warnings.as_deref_mut());
                record_layer(session, clip, time_us, &applied);
                frame = next;
            } else if session.intent() == Intent::Export {
                crate::render::fault::missing_layer(
                    session,
                    crate::render::fault::Backend::Software,
                    clip,
                    time_us,
                );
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
    session: &mut Session,
    warnings: Option<&mut [InputWarnings]>,
) -> Result<Frame, String> {
    let (clip, picture, background_picture, matte_fault) = match cover {
        Cover::Adjustment(clip) => (clip, None, None, None),
        Cover::Generator(clip, pattern) => (clip, Some(generated(pattern, output)?), None, None),
        Cover::Picture {
            clip,
            media,
            source_us,
            blend,
        } => {
            let source_frame = picture(media, clip, source_us, blend, source)?;
            let background_frame = if clip.blurred_background && clip.background_matte.is_some() {
                Some(source_frame.clone())
            } else {
                None
            };
            let (frame, fault) = match &clip.background_matte {
                Some(matte) => crate::matting::apply(source_frame, media, matte, source_us),
                None => (source_frame, None),
            };
            (clip, Some(frame), background_frame, fault)
        }
    };
    if clip.blurred_background {
        let background = background_picture
            .as_ref()
            .or(picture.as_ref())
            .ok_or_else(|| "Blurred background requires a visual clip".to_string())?;
        let (frame, applied) = super::blurred_background::draw(
            clip,
            background,
            picture.as_ref().unwrap_or(background),
            output,
            source,
            backdrop,
            warnings,
        )?;
        record_layer(session, clip, output.time_us, &applied);
        if let Some(reason) = matte_fault {
            super::observe::missing_matte(session, clip, output.time_us, reason);
        }
        return Ok(frame);
    }
    let lut = clip_lut(clip, source)?;
    let layer = layer_for(
        picture.as_ref().unwrap_or(backdrop),
        clip,
        lut.as_ref(),
        output.time_us,
    );
    let (frame, applied) = draw_layer(backdrop, layer, output, warnings);
    record_layer(session, clip, output.time_us, &applied);
    if let Some(reason) = matte_fault {
        super::observe::missing_matte(session, clip, output.time_us, reason);
    }
    Ok(frame)
}

pub(super) fn draw_layer(
    backdrop: &Frame,
    layer: Layer<'_>,
    output: Output,
    warnings: Option<&mut [InputWarnings]>,
) -> (Frame, Vec<&'static str>) {
    let grain = GrainAtlas::shared();
    match warnings {
        Some(warnings) => compose_for_diagnostics(backdrop, layer, output, grain, warnings),
        None => compose_onto_reporting(backdrop, layer, output, grain),
    }
}

fn picture(
    media: &Media,
    clip: &Clip,
    source_us: Us,
    blend: Option<TimedBlend>,
    source: &dyn FrameSource,
) -> Result<Frame, String> {
    let decode = |time| source.interpreted_frame(media, clip, time);
    let frame = match blend {
        Some(blend) => blended(media, clip, blend, decode)?,
        None => decode(source_us)?,
    };
    let colour = frame.colour().or_else(|| {
        let choice = crate::reference::timeline::source::clip_source_choice(media, clip, false);
        if choice.is_proxy() {
            None
        } else {
            crate::reference::timeline::source::clip_colour(media, clip)
        }
    });
    let frame = if media.kind == MediaKind::Image && frame.still_gamut().is_none() {
        frame.as_still(Gamut::Rec709)
    } else {
        frame
    };
    Ok(frame.with_colour(colour))
}

fn blended(
    media: &Media,
    clip: &Clip,
    blend: TimedBlend,
    decode: impl Fn(Us) -> Result<Frame, String>,
) -> Result<Frame, String> {
    let lower = decode(blend.lower_us)?;
    let upper = decode(blend.upper_us)?;
    let key = format!(
        "{}|{:?}|{}|{}",
        media.id,
        crate::reference::timeline::source::decoder_signal(media, clip),
        blend.lower_us,
        blend.upper_us
    );
    blend_pair(&key, &lower, &upper, blend.weight)
}

fn generated(pattern: crate::model::Generator, output: Output) -> Result<Frame, String> {
    let pixels =
        crate::reference::generator::image(&pattern, output.width as i32, output.height as i32);
    let pixels: Vec<i32> = pixels.into_iter().map(|pixel| pixel as i32).collect();
    super::frame_from_argb(output.width, output.height, &pixels)
        .ok_or_else(|| "Generator produced no picture".into())
}

pub(super) fn clip_lut(clip: &Clip, source: &dyn FrameSource) -> Result<Option<Lut3d>, String> {
    clip.lut_path
        .as_deref()
        .map(|path| source.lut(path))
        .transpose()
}

pub(super) fn layer_for<'a>(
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

pub(super) fn incoming(clip: &Clip, time_us: Us) -> Option<ActiveTransition> {
    clip.transition_in
        .as_ref()
        .map(|transition| ActiveTransition {
            kind: transition.kind,
            progress: progress_at(Some(transition.duration_us), time_us - clip.start_us),
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::gles::intended_stages;

    #[test]
    fn mastered_output_composites_alpha_before_encoding() {
        let composite = Frame::from_fn(1, 1, |_, _| [0.8, 0.4, 0.2, 0.25]);
        let encoded = encode_frame(&composite, |rgb| rgb.map(|value| value.sqrt() as f32));
        let pixel = encoded.pixel(0, 0);
        for (actual, expected) in
            pixel
                .into_iter()
                .zip([0.2_f32.sqrt(), 0.1_f32.sqrt(), 0.05_f32.sqrt(), 1.0])
        {
            assert!((actual - expected).abs() < 1e-6);
        }
    }

    fn graded_clip() -> Clip {
        let mut clip = Clip {
            id: "clip".into(),
            ..Clip::default()
        };
        clip.color.saturation = 0.5;
        clip
    }

    #[test]
    fn a_layer_that_draws_every_intended_stage_completes() {
        let clip = graded_clip();
        let mut session = Session::new(Intent::Interactive);
        record_layer(&mut session, &clip, 0, &intended_stages(&clip));
        assert_eq!(require_complete(&session), Ok(()));
    }

    #[test]
    fn an_unobserved_required_stage_fails_with_its_stage_and_clip() {
        let clip = graded_clip();
        let mut session = Session::new(Intent::Interactive);
        record_layer(&mut session, &clip, 0, &[]);
        assert_eq!(
            require_complete(&session),
            Err("softwareStagesIncomplete: grade on clip clip: notDrawn".into())
        );
    }

    #[test]
    fn an_interactive_grade_gap_is_reported_as_degraded_not_as_a_failed_frame() {
        let clip = graded_clip();
        let mut session = Session::new(Intent::Interactive);
        record_layer(&mut session, &clip, 0, &[]);
        assert_eq!(
            Degraded::of(&session),
            Degraded {
                matte: false,
                grade: true,
            }
        );
    }
}
