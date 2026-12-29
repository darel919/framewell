use super::measurement::{Measurement, Sampling, measure_iter_with_sampling};
#[cfg(target_os = "android")]
use super::plan::Prepared;
use super::plan::{ScopePlanOptions, prepare_with_options, timeline};
#[cfg(not(target_os = "android"))]
use super::replay::composite;
use super::replay::{Titles, source_frame};
use super::route::{Analysis, Route, Timeline};
#[cfg(any(target_os = "android", test))]
use super::signal::Depth;
use super::signal::Signal;
use super::tap::Tap;
#[cfg(target_os = "android")]
use crate::color::master::encode_composite;
use crate::color::master::simulate_target;
#[cfg(target_os = "android")]
use crate::compositor::Domain;
use crate::compositor::Frame;
#[cfg(target_os = "android")]
use crate::model::Renderer as SelectedRenderer;
use crate::model::{Project, Us};
#[cfg(any(target_os = "android", test))]
use crate::render::software::plan::SourceNeed;
use crate::render::sources::{Origin, Sources};

pub struct CaptureRequest<'a> {
    pub project: &'a Project,
    pub tap: Tap,
    pub clip_id: Option<&'a str>,
    pub time_us: Us,
    pub options: ScopePlanOptions,
    pub sources: &'a mut Sources,
    pub origin: &'a dyn Origin,
    pub titles: &'a dyn Titles,
}

pub fn capture(
    project: &Project,
    tap: Tap,
    clip_id: Option<&str>,
    time_us: Us,
    sources: &mut Sources,
    origin: &dyn Origin,
    titles: &dyn Titles,
) -> Result<Measurement, String> {
    capture_with_options(CaptureRequest {
        project,
        tap,
        clip_id,
        time_us,
        options: ScopePlanOptions::default(),
        sources,
        origin,
        titles,
    })
}

pub fn capture_with_options(request: CaptureRequest<'_>) -> Result<Measurement, String> {
    let CaptureRequest {
        project,
        tap,
        clip_id,
        time_us,
        options,
        sources,
        origin,
        titles,
    } = request;
    let prepared = prepare_with_options(project, tap, clip_id, time_us, options)?;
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

#[cfg(target_os = "android")]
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
            ReplayMeasurement {
                project: &prepared.project,
                tap: prepared.tap,
                time_us: prepared.time_us,
                size: prepared.size,
                analysis,
                needs: &prepared.needs,
                frames,
                titles,
            },
            Sampling::CpuReplay,
        );
    }
    let renderer = prepared_renderer(prepared);
    if prepared.tap == Tap::Program && renderer == SelectedRenderer::Vulkan {
        return measure_vulkan_program(prepared, analysis, sources, origin, titles);
    }
    let mut plan = frame_plan(
        &prepared.project,
        prepared.time_us,
        prepared.size,
        prepared.options.use_proxies,
        prepared.options.effects,
    )?;
    plan.rasterize_text(|style, size, scale| titles.title(style, size, scale))?;
    let needs: Vec<_> = plan.sources().cloned().collect();
    let frames = sources.frames(origin, &needs)?;
    if frames.len() != needs.len() {
        return Err("the scope render plan and decoded sources differ".to_owned());
    }
    if matches!(
        renderer,
        SelectedRenderer::Vulkan | SelectedRenderer::Software
    ) {
        return measure_renderer_replay(
            renderer,
            ReplayMeasurement {
                project: &prepared.project,
                tap: prepared.tap,
                time_us: prepared.time_us,
                size: prepared.size,
                analysis,
                needs: &needs,
                frames,
                titles,
            },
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
            ReplayMeasurement {
                project: &prepared.project,
                tap: prepared.tap,
                time_us: prepared.time_us,
                size: prepared.size,
                analysis,
                needs: &needs,
                frames,
                titles,
            },
            Sampling::SoftwareFallback,
        ),
    }
}

#[cfg(target_os = "android")]
fn measure_vulkan_program(
    prepared: &Prepared<'_>,
    analysis: Analysis,
    sources: &mut Sources,
    origin: &dyn Origin,
    titles: &dyn Titles,
) -> Result<Measurement, String> {
    let plan = vulkan_program_plan(prepared, titles)?;
    let hdr = vulkan_hdr_transfer(analysis.signal);
    let words = render_vulkan_program(prepared, &plan, sources, origin, hdr)?;
    let pixels = words
        .iter()
        .copied()
        .map(|word| vulkan_rgb(word, analysis.depth));
    measure_iter_with_sampling(
        prepared.size.0,
        prepared.size.1,
        analysis.signal,
        analysis.depth,
        Sampling::VulkanReadback,
        pixels,
    )
    .ok_or_else(|| {
        vulkan_unavailable("the Vulkan Program readback dimensions are invalid".to_owned())
    })
}

#[cfg(target_os = "android")]
fn vulkan_program_plan<'a>(
    prepared: &'a Prepared<'_>,
    titles: &dyn Titles,
) -> Result<crate::render::gles::FramePlan<'a>, String> {
    let mut plan = crate::render::gles::frame_plan(
        &prepared.project,
        prepared.time_us,
        prepared.size,
        prepared.options.use_proxies,
        prepared.options.effects,
    )
    .map_err(vulkan_unavailable)?;
    plan.rasterize_text(|style, size, scale| titles.title(style, size, scale))
        .map_err(vulkan_unavailable)?;
    Ok(plan)
}

#[cfg(target_os = "android")]
fn render_vulkan_program(
    prepared: &Prepared<'_>,
    plan: &crate::render::gles::FramePlan<'_>,
    sources: &mut Sources,
    origin: &dyn Origin,
    hdr: Option<crate::monitor::HdrTransfer>,
) -> Result<Vec<u32>, String> {
    let decode =
        prepared.options.zero_copy && prepared_renderer(prepared) == SelectedRenderer::Vulkan;
    let mut renderer = crate::render::vulkan::Renderer::open_preview(prepared.size, decode)
        .map_err(vulkan_unavailable)?;
    let mut session = crate::render::fault::Session::new(crate::render::fault::Intent::Diagnostic);
    let direct_need = decode
        .then(|| plan.surface_decode_need())
        .flatten()
        .filter(|_| renderer.can_import_decoder());
    let direct = direct_need
        .map(|need| render_vulkan_surface(&mut renderer, plan, need, origin, &mut session, hdr));
    let fault = match direct {
        Some(Ok(fault)) => fault,
        Some(Err(reason)) if reason.starts_with("renderer.busy:") => {
            return Err(vulkan_unavailable(reason));
        }
        Some(Err(_)) => {
            drop(renderer);
            renderer = crate::render::vulkan::Renderer::open_preview(prepared.size, false)
                .map_err(vulkan_unavailable)?;
            session = crate::render::fault::Session::new(crate::render::fault::Intent::Diagnostic);
            render_vulkan_copy(&mut renderer, plan, sources, origin, &mut session, hdr)?
        }
        None => render_vulkan_copy(&mut renderer, plan, sources, origin, &mut session, hdr)?,
    };
    if fault {
        return Err(vulkan_unavailable(
            "the Vulkan Program render substituted a required stage".to_owned(),
        ));
    }
    let words = renderer
        .scope_output_words(hdr)
        .map_err(vulkan_unavailable)?;
    Ok(words)
}

#[cfg(target_os = "android")]
fn prepared_renderer(prepared: &Prepared<'_>) -> SelectedRenderer {
    if prepared.options.exact_preview {
        if let Some(renderer) = prepared.options.renderer {
            return renderer;
        }
    }
    crate::render::renderer::for_project(prepared.project.renderer, &prepared.project).renderer
}

#[cfg(target_os = "android")]
fn render_vulkan_surface(
    renderer: &mut crate::render::vulkan::Renderer,
    plan: &crate::render::gles::FramePlan<'_>,
    need: &SourceNeed,
    origin: &dyn Origin,
    session: &mut crate::render::fault::Session,
    hdr: Option<crate::monitor::HdrTransfer>,
) -> Result<bool, String> {
    let track = need
        .video_track_index
        .ok_or_else(|| format!("{} has no selected source video track", need.media_id))?;
    let mut decoder = crate::media::ndk::surface_video::Decoder::open(
        origin.open(&need.location)?,
        track as usize,
        need.source_us,
        need.hdr,
    )?;
    let picture = decoder.picture(need.source_us)?;
    renderer.draw_surface(plan, picture, session, hdr)
}

#[cfg(target_os = "android")]
fn render_vulkan_copy(
    renderer: &mut crate::render::vulkan::Renderer,
    plan: &crate::render::gles::FramePlan<'_>,
    sources: &mut Sources,
    origin: &dyn Origin,
    session: &mut crate::render::fault::Session,
    hdr: Option<crate::monitor::HdrTransfer>,
) -> Result<bool, String> {
    let needs: Vec<_> = plan.sources().cloned().collect();
    let frames = sources.frames(origin, &needs)?;
    if frames.len() != needs.len() {
        return Err("the Vulkan Program plan and decoded sources differ".to_owned());
    }
    renderer.draw_preview(
        plan,
        crate::render::gles::android::composition::Pictures::Decoded(&frames),
        session,
        hdr,
    )
}

#[cfg(target_os = "android")]
fn vulkan_hdr_transfer(signal: Signal) -> Option<crate::monitor::HdrTransfer> {
    match signal {
        Signal::Sdr => None,
        Signal::Hlg => Some(crate::monitor::HdrTransfer::Hlg),
        Signal::Pq => Some(crate::monitor::HdrTransfer::Pq),
    }
}

#[cfg(target_os = "android")]
fn vulkan_unavailable(reason: String) -> String {
    format!("scope.unavailable:vulkanProgramReadback: {reason}")
}

#[cfg(any(target_os = "android", test))]
fn vulkan_rgb(word: u32, depth: Depth) -> [f32; 3] {
    match depth {
        Depth::Eight => {
            let [red, green, blue, _] = word.to_le_bytes();
            [red, green, blue].map(|code| f32::from(code) / 255.0)
        }
        Depth::Ten => [
            (word & 0x3ff) as f32 / 1023.0,
            ((word >> 10) & 0x3ff) as f32 / 1023.0,
            ((word >> 20) & 0x3ff) as f32 / 1023.0,
        ],
    }
}

#[cfg(any(target_os = "android", test))]
struct ReplayMeasurement<'a> {
    project: &'a Project,
    tap: Tap,
    time_us: Us,
    size: (usize, usize),
    analysis: Analysis,
    needs: &'a [SourceNeed],
    frames: Vec<Frame>,
    titles: &'a dyn Titles,
}

#[cfg(any(target_os = "android", test))]
fn measure_replay(
    replay: ReplayMeasurement<'_>,
    sampling: Sampling,
) -> Result<Measurement, String> {
    let ReplayMeasurement {
        project,
        tap,
        time_us,
        size,
        analysis,
        needs,
        frames,
        titles,
    } = replay;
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
    replay: ReplayMeasurement<'_>,
) -> Result<Measurement, String> {
    if !matches!(
        renderer,
        crate::model::Renderer::Vulkan | crate::model::Renderer::Software
    ) {
        return Err("The renderer does not use CPU scope replay".into());
    }
    measure_replay(replay, Sampling::CpuReplay)
}

#[cfg(test)]
mod tests {
    #[test]
    fn vulkan_scope_samples_preserve_channel_order_and_depth() {
        use super::{Depth, vulkan_rgb};

        assert_eq!(
            vulkan_rgb(0xff80_4001, Depth::Eight),
            [1.0 / 255.0, 64.0 / 255.0, 128.0 / 255.0],
        );
        assert_eq!(
            vulkan_rgb(0xeff8_0001, Depth::Ten),
            [1.0 / 1023.0, 512.0 / 1023.0, 767.0 / 1023.0],
        );
    }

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
    fn vulkan_clip_scope_replay_measures_a_known_pq_frame() {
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
        let prepared = super::super::plan::prepare(&project, Tap::Clip, Some("pq-clip"), 0)
            .expect("Vulkan program scope prepares");
        assert_eq!(prepared.route, Route::Analyze(analysis));
        let code = 0.580_689;
        let measured = measure_renderer_replay(
            Renderer::Vulkan,
            ReplayMeasurement {
                project: prepared.project.as_ref(),
                tap: Tap::Clip,
                time_us: prepared.time_us,
                size: prepared.size,
                analysis,
                needs: &prepared.needs,
                frames: vec![Frame::from_fn(1, 1, |_, _| [code, code, code, 1.0])],
                titles: &EmptyTitles,
            },
        )
        .expect("Vulkan scope replay completes");
        assert_eq!(measured.signal, Signal::Pq);
        assert_eq!(measured.depth.bits(), 10);
        assert_eq!(measured.sampling, Sampling::CpuReplay);
        assert_eq!(measured.samples, 1);
        assert_eq!(measured.histogram[594], 1);
    }
}
