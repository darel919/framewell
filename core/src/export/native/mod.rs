mod audio;
mod held;
pub(crate) mod images;
mod pictures;

use super::delivery::DeliveryTarget;
use super::geometry::Size;
use super::identity::Preset;
use super::light::Luminance;
use super::light::meter::Meter;
use super::range::ExportRange;
use super::route::{P010, RouteProblem, SURFACE, Video, zero_copy_eligible};
use super::timing::{index_at_or_after, time_us};
use crate::media::ndk::encode::{Encoder, Settings, Signal, Surface};
use crate::model::{ColourTransfer, Project, Renderer, TextStyle};
use crate::render::fault::{Intent, Ledger, Session, Span, checkpoint};
use crate::render::frame_evidence::{FaultStatus, FrameEvidence, FrameFacts, source_ids};
use crate::render::gles::android::{self, composition::Pictures as GpuPictures};
use crate::render::gles::frame_plan;
use crate::render::mastering::managed;
use crate::render::scopes::signal::Signal as FrameSignal;
use crate::render::software::plan::needs;
use crate::render::software::{frame_from_argb, render_delivery_observed};
use crate::render::vulkan;
use held::Held;
use pictures::Pictures;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const CANCELLED: &str = "Export cancelled";

pub trait Host: crate::render::sources::Origin {
    fn text(&self, style: &TextStyle, size: (usize, usize), scale: f32)
    -> Result<Vec<i32>, String>;
    fn progress(&self, fraction: f32) -> Result<(), String>;
    fn log_encoder(&self, name: &str) -> Result<(), String>;
}

#[derive(Deserialize)]
pub struct Request {
    project: Project,
    preset: Preset,
    range: ExportRange,
    #[serde(rename = "frameOriginUs")]
    frame_origin_us: Option<i64>,
    path: String,
    size: Size,
    video: Option<Video>,
    target: Option<DeliveryTarget>,
    #[serde(default)]
    ledger: Option<Ledger>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    ledger: Ledger,
    held: Option<Held>,
    luminance: Option<Luminance>,
    frame_evidence: Option<Value>,
    first_frame_evidence: Option<Value>,
    zero_copy_fallback: bool,
}

struct RenderedVideo {
    luminance: Option<Luminance>,
    first: FrameEvidence,
    frame: FrameEvidence,
}

impl Outcome {
    fn settle(
        session: &Session,
        range: ExportRange,
        video: Option<RenderedVideo>,
        zero_copy_fallback: bool,
    ) -> Self {
        let span = Span {
            start_us: range.start_us,
            end_us: range.end_us,
        };
        let held = checkpoint(session, span, || ())
            .err()
            .and_then(|hold| Held::checkpoint(hold, range));
        Self {
            ledger: session.ledger().clone(),
            held,
            luminance: video.as_ref().and_then(|video| video.luminance),
            frame_evidence: video.as_ref().map(|video| video.frame.to_json()),
            first_frame_evidence: video.as_ref().map(|video| video.first.to_json()),
            zero_copy_fallback,
        }
    }
}

pub fn render(mut request: Request, host: &dyn Host) -> Result<Outcome, String> {
    if request.range.start_us < 0 || request.range.end_us <= request.range.start_us {
        return Err("Invalid export range".into());
    }
    let ledger = request.ledger.take().unwrap_or_default();
    let mut session = Session::resume(Intent::Export, ledger.clone());
    if request.video.is_some()
        && crate::matting::export_problem(
            &request.project,
            Some((request.range.start_us, request.range.end_us)),
        )
    {
        return Ok(Outcome {
            ledger: session.ledger().clone(),
            held: Some(Held::route(
                RouteProblem::MatteUnsupported,
                request.range,
                None,
            )),
            luminance: None,
            frame_evidence: None,
            first_frame_evidence: None,
            zero_copy_fallback: false,
        });
    }
    let (video, zero_copy_fallback) = match request.video.as_ref() {
        Some(video) => {
            match render_video_with_fallback(&request, video, host, &mut session, &ledger) {
                Err(reason) if crate::retime::has_reverse_picture(&request.project) => {
                    return Ok(Outcome {
                        ledger: session.ledger().clone(),
                        held: Some(Held::route(
                            RouteProblem::ReverseRenderFailed,
                            request.range,
                            Some(reason),
                        )),
                        luminance: None,
                        frame_evidence: None,
                        first_frame_evidence: None,
                        zero_copy_fallback: false,
                    });
                }
                result => {
                    let (video, fallback) = result?;
                    (Some(video), fallback)
                }
            }
        }
        None => {
            audio::render(&request, host)?;
            (None, false)
        }
    };
    Ok(Outcome::settle(
        &session,
        request.range,
        video,
        zero_copy_fallback,
    ))
}

fn render_video_with_fallback(
    request: &Request,
    video: &Video,
    host: &dyn Host,
    session: &mut Session,
    ledger: &Ledger,
) -> Result<(RenderedVideo, bool), String> {
    match render_video(request, video, host, session) {
        Err(reason)
            if video.zero_copy
                && reason != CANCELLED
                && session.ledger().refusals().next().is_none() =>
        {
            let Some(copy) = video.fallback.as_deref() else {
                return Err(reason);
            };
            *session = Session::resume(Intent::Export, ledger.clone());
            render_video(request, copy, host, session).map(|luminance| (luminance, true))
        }
        result => result.map(|luminance| (luminance, false)),
    }
}

fn render_video(
    request: &Request,
    video: &Video,
    host: &dyn Host,
    session: &mut Session,
) -> Result<RenderedVideo, String> {
    let target = request.target.as_ref().ok_or("Delivery target missing")?;
    if video.renderer == Renderer::Vulkan && video.format == SURFACE && !zero_copy_eligible(target)
    {
        return Err("Vulkan encoder surface colour parity has not been verified".into());
    }
    if target.android_transfer() != video.transfer {
        return Err("Encoder route differs from delivery target".into());
    }
    if video.renderer != Renderer::Software
        && (target.depth != 8 || target.colour_transfer() != ColourTransfer::Sdr)
    {
        return Err(
            "HDR delivery requires P010 encoder input. The GPU delivery surfaces output RGBA8 SDR."
                .into(),
        );
    }
    let size = (request.size.width as usize, request.size.height as usize);
    let rate = request.preset.frame_rate;
    let settings = Settings {
        mime: &target.mime,
        bitrate: request.preset.video_bitrate as i32,
        size,
        fps: rate.fps() as f32,
        high_profile: false,
        video,
    };
    let (mut encoder, surface) = Encoder::video_with(settings, Signal::of(target), &request.path)?;
    host.log_encoder(&encoder.name()?)?;
    let mut gpu = match (surface, video.renderer) {
        (Some(Surface::Gles(renderer)), Renderer::OpenGlEs) => Some(Gpu::Gles(renderer)),
        (Some(Surface::Vulkan(window)), Renderer::Vulkan) => {
            encoder.expect_frame_step(time_us(rate, 1));
            let renderer = vulkan::Renderer::open_export(size, &window)?;
            Some(Gpu::VulkanSurface(Box::new(renderer), window))
        }
        (None, Renderer::Vulkan) => {
            Some(Gpu::Vulkan(Box::new(vulkan::Renderer::open(size, true)?)))
        }
        (None, Renderer::Software) => None,
        _ => return Err("Encoder input layout differs from the selected renderer".into()),
    };
    let managed = managed(&request.project);
    let matte = crate::matting::visible_clips(
        &request.project,
        Some((request.range.start_us, request.range.end_us)),
    )
    .next()
    .is_some();
    let pictures = Pictures::new(host, target.depth > 8, managed || matte, size);
    let origin = request.frame_origin_us.unwrap_or(request.range.start_us);
    if !(0..=request.range.start_us).contains(&origin) {
        return Err("Invalid export frame origin".into());
    }
    let start = index_at_or_after(rate, request.range.start_us - origin);
    let end = index_at_or_after(rate, request.range.end_us - origin);
    if start >= end {
        return Err("The export range contains no video frames".into());
    }
    let mut meter = Meter::for_transfer(target.colour_transfer());
    let mut first_sources = Vec::new();
    let mut last_sources = Vec::new();
    for index in start..end {
        host.progress((index - start) as f32 / (end - start) as f32)?;
        let time = origin + time_us(rate, index);
        let pts = time - request.range.start_us;
        if let Some(renderer) = &mut gpu {
            meter.unmeasured();
            let mut plan = frame_plan(&request.project, time, size, false, true)?;
            plan.rasterize_text(|style, size, scale| host.text(style, size, scale))?;
            let decoded;
            let argb;
            let input = if managed {
                decoded = pictures.managed_inputs(&plan)?;
                GpuPictures::Decoded(&decoded)
            } else {
                argb = pictures.inputs(&plan)?;
                GpuPictures::Argb(&argb)
            };
            renderer.encode(&mut encoder, &plan, input, pts, session)?;
            if index == start {
                first_sources = source_ids(plan.sources());
            }
            if index == end - 1 {
                last_sources = source_ids(plan.sources());
            }
        } else {
            let frame = render_delivery_observed(
                &request.project,
                time,
                size,
                &pictures,
                session,
                target.colour_transfer(),
            )?;
            meter.observe(&frame);
            encoder.picture(&frame, pts, video.convert_sdr)?;
            if index == start {
                first_sources = source_ids(&needs(
                    &request.project,
                    time,
                    (frame.width(), frame.height()),
                )?);
            }
            if index == end - 1 {
                last_sources = source_ids(&needs(
                    &request.project,
                    time,
                    (frame.width(), frame.height()),
                )?);
            }
        }
        pictures.finish_frame();
    }
    let surface = matches!(gpu, Some(Gpu::Gles(_) | Gpu::VulkanSurface(..)));
    encoder.finish(
        surface,
        time_us(rate, end).saturating_sub(request.range.start_us - origin),
    )?;
    let luminance = meter.finish();
    let first_time = origin + time_us(rate, start);
    let first = submitted_frame(request, video, target, session, first_time, first_sources)?;
    let time = origin + time_us(rate, end - 1);
    let frame = submitted_frame(request, video, target, session, time, last_sources)?;
    Ok(RenderedVideo {
        luminance,
        first,
        frame,
    })
}

fn submitted_frame(
    request: &Request,
    video: &Video,
    target: &DeliveryTarget,
    session: &Session,
    time: i64,
    source_ids: Vec<String>,
) -> Result<FrameEvidence, String> {
    let span = Span {
        start_us: time,
        end_us: time.saturating_add(1),
    };
    let fault = if checkpoint(session, span, || ()).is_ok() {
        FaultStatus::Clear
    } else {
        FaultStatus::Held
    };
    let signal = match target.colour_transfer() {
        ColourTransfer::Sdr => Some(FrameSignal::Sdr),
        ColourTransfer::Pq => Some(FrameSignal::Pq),
        ColourTransfer::Hlg => Some(FrameSignal::Hlg),
        ColourTransfer::Other => None,
    };
    super::frame_evidence::describe(
        &request.project,
        FrameFacts {
            time_us: time,
            dimensions: (request.size.width as usize, request.size.height as usize),
            sampled_extent: None,
            plan_hash: 0,
            source_ids,
            proxy_ids: Vec::new(),
            signal,
            precision: (video.format != SURFACE).then_some(if video.format == P010 {
                10
            } else {
                8
            }),
            fault,
        },
        "encoderInput",
        time - request.range.start_us,
    )
}

enum Gpu {
    Gles(Box<android::Renderer>),
    VulkanSurface(Box<vulkan::Renderer>, vulkan::Window),
    Vulkan(Box<vulkan::Renderer>),
}

impl Gpu {
    fn encode(
        &mut self,
        encoder: &mut Encoder,
        plan: &crate::render::gles::FramePlan<'_>,
        input: GpuPictures<'_>,
        pts: i64,
        session: &mut Session,
    ) -> Result<(), String> {
        match self {
            Self::Gles(renderer) => {
                encoder.drain(false)?;
                renderer.encode(plan, input, pts, session)
            }
            Self::VulkanSurface(renderer, window) => {
                encoder.drain(false)?;
                renderer.encode_frame(window, plan, input, pts, session)
            }
            Self::Vulkan(renderer) => {
                let size = (plan.output.width, plan.output.height);
                let pixels = renderer.argb_in(plan, input, session)?;
                let frame = frame_from_argb(size.0, size.1, &pixels)
                    .ok_or("Missing Vulkan export picture")?;
                encoder.picture(&frame, pts, false)
            }
        }
    }
}
