mod audio;
pub(crate) mod images;
mod pictures;

use super::delivery::DeliveryTarget;
use super::geometry::Size;
use super::identity::Preset;
use super::light::Luminance;
use super::light::meter::Meter;
use super::range::ExportRange;
use super::route::Video;
use super::timing::{index_at_or_after, time_us};
use crate::media::ndk::encode::{Encoder, Settings, Signal};
use crate::model::{ColourTransfer, Project, Renderer, TextStyle};
use crate::render::fault::{Intent, Ledger, Session, Span, checkpoint};
use crate::render::gles::android::{self, composition::Pictures as GpuPictures};
use crate::render::gles::frame_plan;
use crate::render::mastering::managed;
use crate::render::software::{frame_from_argb, render_delivery_observed};
use crate::render::vulkan;
use pictures::Pictures;
use serde::{Deserialize, Serialize};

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
    held: Option<String>,
    luminance: Option<Luminance>,
}

impl Outcome {
    fn settle(session: &Session, range: ExportRange, luminance: Option<Luminance>) -> Self {
        let span = Span {
            start_us: range.start_us,
            end_us: range.end_us,
        };
        let held = checkpoint(session, span, || ())
            .err()
            .map(|hold| hold.retry_reason());
        Self {
            ledger: session.ledger().clone(),
            held,
            luminance,
        }
    }
}

pub fn render(mut request: Request, host: &dyn Host) -> Result<Outcome, String> {
    if request.range.start_us < 0 || request.range.end_us <= request.range.start_us {
        return Err("Invalid export range".into());
    }
    let mut session = Session::resume(Intent::Export, request.ledger.take().unwrap_or_default());
    if request.video.is_some()
        && let Some(reason) = crate::matting::export_problem(
            &request.project,
            Some((request.range.start_us, request.range.end_us)),
        )
    {
        return Ok(Outcome {
            ledger: session.ledger().clone(),
            held: Some(reason),
            luminance: None,
        });
    }
    let luminance = match request.video.as_ref() {
        Some(video) => match render_video(&request, video, host, &mut session) {
            Err(reason) if crate::retime::has_reverse_picture(&request.project) => {
                return Ok(Outcome {
                    ledger: session.ledger().clone(),
                    held: Some(reason),
                    luminance: None,
                });
            }
            result => result?,
        },
        None => {
            audio::render(&request, host)?;
            None
        }
    };
    Ok(Outcome::settle(&session, request.range, luminance))
}

fn render_video(
    request: &Request,
    video: &Video,
    host: &dyn Host,
    session: &mut Session,
) -> Result<Option<Luminance>, String> {
    let target = request.target.as_ref().ok_or("Delivery target missing")?;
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
        (Some(renderer), Renderer::OpenGlEs) => Some(Gpu::Gles(Box::new(renderer))),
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
        }
        pictures.finish_frame();
    }
    let surface = matches!(gpu, Some(Gpu::Gles(_)));
    encoder.finish(
        surface,
        time_us(rate, end).saturating_sub(request.range.start_us - origin),
    )?;
    Ok(meter.finish())
}

enum Gpu {
    Gles(Box<android::Renderer>),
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
