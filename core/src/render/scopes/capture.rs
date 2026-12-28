use super::measurement::{Measurement, Sampling, measure_iter_with_sampling};
#[cfg(target_os = "android")]
use super::plan::Prepared;
use super::plan::{SourceNeed, prepare, timeline};
#[cfg(not(target_os = "android"))]
use super::replay::composite;
use super::replay::{Titles, source_frame};
use super::route::{Analysis, Route, Timeline};
use super::signal::Signal;
use super::tap::Tap;
#[cfg(any(target_os = "android", test))]
use crate::color::master::encode_composite;
use crate::color::master::simulate_target;
#[cfg(any(target_os = "android", test))]
use crate::compositor::Domain;
use crate::compositor::Frame;
#[cfg(target_os = "android")]
use crate::model::Renderer as SelectedRenderer;
use crate::model::{Project, Us};
use crate::render::sources::{Origin, Sources};

pub fn capture(
    project: &Project,
    tap: Tap,
    clip_id: Option<&str>,
    time_us: Us,
    sources: &mut Sources,
    origin: &dyn Origin,
    titles: &dyn Titles,
) -> Result<Measurement, String> {
    let prepared = prepare(project, tap, clip_id, time_us)?;
    let analysis = replayable(tap, prepared.route)?;
    if tap == Tap::Source {
        let need = prepared
            .needs
            .first()
            .ok_or_else(|| "the source has no picture".to_owned())?;
        let frame = source_frame(need, sources, origin)?;
        return measure_codes(&frame, analysis, Sampling::SourceDecode);
    }
    #[cfg(target_os = "android")]
    {
        capture_composite(&prepared, analysis, sources, origin, titles)
    }
    #[cfg(not(target_os = "android"))]
    {
        let frame = composite(
            &prepared.project,
            prepared.time_us,
            &prepared.needs,
            sources,
            origin,
            titles,
            encoding_signal(tap, &prepared.project, analysis),
        )?;
        let frame = simulate(tap, &prepared.project, frame);
        measure_codes(&frame, analysis, Sampling::CpuReplay)
    }
}

fn simulate(tap: Tap, project: &Project, frame: Frame) -> Frame {
    match (tap, timeline(project)) {
        (Tap::Simulation, Timeline::Hdr(signal)) => {
            frame.converted(None, |rgb| simulate_target(signal.transfer(), rgb))
        }
        _ => frame,
    }
}

fn encoding_signal(tap: Tap, project: &Project, analysis: Analysis) -> Signal {
    match (tap, timeline(project)) {
        (Tap::Simulation, Timeline::Hdr(signal)) => signal,
        _ => analysis.signal,
    }
}

fn replayable(_tap: Tap, route: Route) -> Result<Analysis, String> {
    match route {
        Route::Unavailable(reason) => Err(format!("scope unavailable: {}", reason.name())),
        #[cfg(not(target_os = "android"))]
        Route::Analyze(analysis) if _tap == Tap::Source && analysis.signal != Signal::Sdr => {
            Err("HDR source scopes are measured by the native 10-bit decoder".to_owned())
        }
        Route::Analyze(analysis) => Ok(analysis),
    }
}

fn measure_codes(
    frame: &Frame,
    analysis: Analysis,
    sampling: Sampling,
) -> Result<Measurement, String> {
    let pixels = (0..frame.height()).flat_map(|y| {
        (0..frame.width()).map(move |x| {
            let [red, green, blue, _] = frame.pixel(x, y);
            [red, green, blue]
        })
    });
    measure_iter_with_sampling(
        frame.width(),
        frame.height(),
        analysis.signal,
        analysis.depth,
        sampling,
        pixels,
    )
    .ok_or_else(|| "the scope frame has no pixels".to_owned())
}

#[cfg(any(target_os = "android", test))]
fn measure_linear(
    size: (usize, usize),
    project: &Project,
    tap: Tap,
    analysis: Analysis,
    sampling: Sampling,
    pixels: impl IntoIterator<Item = [f32; 4]>,
) -> Result<Measurement, String> {
    let (width, height) = size;
    let signal = analysis.signal;
    let encoded = encoding_signal(tap, project, analysis);
    let domain = crate::render::mastering::delivery_domain(project);
    let values = pixels.into_iter().map(move |[red, green, blue, _]| {
        let rgb = [red, green, blue];
        let Domain::Mastered(master) = domain else {
            return rgb;
        };
        let code = encode_composite(master, encoded.transfer(), rgb.map(f64::from));
        if tap == Tap::Simulation {
            simulate_target(encoded.transfer(), code)
        } else {
            code
        }
    });
    measure_iter_with_sampling(width, height, signal, analysis.depth, sampling, values)
        .ok_or_else(|| "the scope frame has no pixels".to_owned())
}

#[cfg(target_os = "android")]
fn capture_composite(
    prepared: &Prepared<'_>,
    analysis: Analysis,
    sources: &mut Sources,
    origin: &dyn Origin,
    titles: &dyn Titles,
) -> Result<Measurement, String> {
    use crate::render::fault::{Intent, Session};
    use crate::render::gles::android::Renderer;
    use crate::render::gles::android::composition::Pictures;
    use crate::render::gles::frame_plan;

    if crate::matting::has_visible(&prepared.project)
        || crate::render::renderer::requires_blurred_background(&prepared.project)
    {
        let frames = sources.frames(origin, &prepared.needs)?;
        return measure_replay(
            &prepared.project,
            prepared.tap,
            prepared.time_us,
            prepared.size,
            analysis,
            &prepared.needs,
            frames,
            titles,
            Sampling::CpuReplay,
        );
    }
    let mut plan = frame_plan(
        &prepared.project,
        prepared.time_us,
        prepared.size,
        false,
        true,
    )?;
    plan.rasterize_text(|style, size, scale| titles.title(style, size, scale))?;
    let needs: Vec<_> = plan.sources().cloned().collect();
    let frames = sources.frames(origin, &needs)?;
    if frames.len() != needs.len() {
        return Err("the scope render plan and decoded sources differ".to_owned());
    }
    let renderer =
        crate::render::renderer::for_project(prepared.project.renderer, &prepared.project).renderer;
    if matches!(
        renderer,
        SelectedRenderer::Vulkan | SelectedRenderer::Software
    ) {
        return measure_renderer_replay(
            renderer,
            &prepared.project,
            prepared.tap,
            prepared.time_us,
            prepared.size,
            analysis,
            &needs,
            frames,
            titles,
        );
    }
    let rendered = if renderer == SelectedRenderer::OpenGlEs {
        Renderer::scope_preview(prepared.size).and_then(|mut renderer| {
            let mut session = Session::new(Intent::Diagnostic);
            let (pixels, fault) =
                renderer.scope_composite(&plan, Pictures::Decoded(&frames), &mut session)?;
            if fault {
                return Err("the GPU scope render substituted a required stage".to_owned());
            }
            Ok(pixels)
        })
    } else {
        Err("the active renderer does not expose a scope readback".to_owned())
    };
    match rendered {
        Ok(pixels) => measure_linear(
            prepared.size,
            &prepared.project,
            prepared.tap,
            analysis,
            Sampling::GlesReadback,
            pixels,
        ),
        Err(reason) if reason == "the GPU scope render substituted a required stage" => {
            Err("scope unavailable: the preview substituted a required stage".to_owned())
        }
        Err(_) => measure_replay(
            &prepared.project,
            prepared.tap,
            prepared.time_us,
            prepared.size,
            analysis,
            &needs,
            frames,
            titles,
            Sampling::SoftwareFallback,
        ),
    }
}

#[cfg(any(target_os = "android", test))]
fn measure_replay(
    project: &Project,
    tap: Tap,
    time_us: Us,
    size: (usize, usize),
    analysis: Analysis,
    needs: &[SourceNeed],
    frames: Vec<Frame>,
    titles: &dyn Titles,
    sampling: Sampling,
) -> Result<Measurement, String> {
    let frame = super::replay::composite_frames(
        project,
        time_us,
        size,
        needs
            .iter()
            .zip(frames)
            .map(|(need, frame)| {
                (
                    need.media_id.clone(),
                    need.source_us,
                    need.reversed,
                    need.signal,
                    frame,
                )
            })
            .collect(),
        encoding_signal(tap, project, analysis),
        titles,
    )?;
    let frame = simulate(tap, project, frame);
    measure_codes(&frame, analysis, sampling)
}

#[cfg(any(target_os = "android", test))]
fn measure_renderer_replay(
    renderer: crate::model::Renderer,
    project: &Project,
    tap: Tap,
    time_us: Us,
    size: (usize, usize),
    analysis: Analysis,
    needs: &[SourceNeed],
    frames: Vec<Frame>,
    titles: &dyn Titles,
) -> Result<Measurement, String> {
    if !matches!(
        renderer,
        crate::model::Renderer::Vulkan | crate::model::Renderer::Software
    ) {
        return Err("The renderer does not use CPU scope replay".into());
    }
    measure_replay(
        project,
        tap,
        time_us,
        size,
        analysis,
        needs,
        frames,
        titles,
        Sampling::CpuReplay,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{
        Clip, ColourIntent, ColourStandard, ColourTags, ColourTransfer, Media, MediaKind, Project,
        Renderer, Sequence, SequenceColourPolicy, TextStyle, Track, TrackKind,
    };

    struct EmptyTitles;

    impl Titles for EmptyTitles {
        fn title(
            &self,
            _style: &TextStyle,
            _size: (usize, usize),
            _scale: f32,
        ) -> Result<Vec<i32>, String> {
            Ok(Vec::new())
        }
    }

    #[test]
    fn vulkan_scope_dispatch_replays_and_measures_a_known_pq_frame() {
        let project = Project {
            renderer: Renderer::Vulkan,
            active_sequence_id: "main".into(),
            media: vec![Media {
                id: "pq-source".into(),
                uri: "pq-source.mp4".into(),
                kind: MediaKind::Video,
                width: 1,
                height: 1,
                duration_us: 1,
                colour: Some(ColourTags {
                    standard: ColourStandard::Bt2020,
                    transfer: ColourTransfer::Pq,
                }),
                ..Media::default()
            }],
            sequences: vec![Sequence {
                id: "main".into(),
                width: 1,
                height: 1,
                colour_policy: SequenceColourPolicy {
                    intent: ColourIntent::Pq,
                    ..Default::default()
                },
                tracks: vec![Track {
                    id: "video".into(),
                    kind: TrackKind::Video,
                    clips: vec![Clip {
                        id: "pq-clip".into(),
                        media_id: Some("pq-source".into()),
                        duration_us: 1,
                        ..Clip::default()
                    }],
                    ..Track::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        let analysis = Analysis {
            signal: Signal::Pq,
            depth: super::super::signal::Depth::Ten,
        };
        let prepared = super::super::plan::prepare(&project, Tap::Program, None, 0)
            .expect("Vulkan program scope prepares");
        assert_eq!(prepared.route, Route::Analyze(analysis));
        let code = 0.580_689;
        let measured = measure_renderer_replay(
            Renderer::Vulkan,
            prepared.project.as_ref(),
            Tap::Program,
            prepared.time_us,
            prepared.size,
            analysis,
            &prepared.needs,
            vec![Frame::from_fn(1, 1, |_, _| [code, code, code, 1.0])],
            &EmptyTitles,
        )
        .expect("Vulkan scope replay completes");
        assert_eq!(measured.signal, Signal::Pq);
        assert_eq!(measured.depth.bits(), 10);
        assert_eq!(measured.sampling, Sampling::CpuReplay);
        assert_eq!(measured.samples, 1);
        assert_eq!(measured.histogram[594], 1);
    }
}
