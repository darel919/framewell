mod audio;
mod pictures;

use super::geometry::Size;
use super::identity::Preset;
use super::range::ExportRange;
use super::route::Video;
use super::timing::{index_at_or_after, time_us};
use crate::media::ndk::encode::{Encoder, Settings};
use crate::model::Project;
use crate::render::gles::frame_plan;
use crate::render::software::{frame_from_argb, render_frame_at};
use crate::render::vulkan;
use pictures::Pictures;
use serde::Deserialize;

pub trait Host {
    fn open(&self, uri: &str) -> Result<(i32, i64, i64), String>;
    fn progress(&self, fraction: f32) -> Result<(), String>;
    fn log_encoder(&self, name: &str) -> Result<(), String>;
}

#[derive(Deserialize)]
pub struct Request {
    project: Project,
    preset: Preset,
    range: ExportRange,
    path: String,
    size: Size,
    video: Option<Video>,
}

pub fn render(request: Request, host: &dyn Host) -> Result<(), String> {
    if request.range.start_us < 0 || request.range.duration_us() <= 0 {
        return Err("Invalid export range".into());
    }
    match request.video.as_ref() {
        Some(video) => render_video(&request, video, host),
        None => audio::render(&request, host),
    }
}

fn render_video(request: &Request, video: &Video, host: &dyn Host) -> Result<(), String> {
    let size = (request.size.width as usize, request.size.height as usize);
    let rate = request.preset.frame_rate;
    let settings = Settings {
        mime: &request.preset.video_mime,
        bitrate: request.preset.video_bitrate as i32,
        size,
        fps: rate.fps() as f32,
        delivery: request.preset.delivery.is_some(),
        video,
    };
    let (mut encoder, mut gpu) = Encoder::video(settings, &request.path)?;
    host.log_encoder(&encoder.name()?)?;
    let mut vulkan = (video.renderer == crate::model::Renderer::Vulkan)
        .then(|| vulkan::Renderer::open(size, true))
        .transpose()?;
    let pictures = Pictures::new(host, request.preset.hdr);
    let frames = index_at_or_after(rate, request.range.duration_us());
    for index in 0..frames {
        host.progress(index as f32 / frames as f32)?;
        let pts = time_us(rate, index);
        let time = request.range.start_us + pts;
        if let Some(renderer) = &mut gpu {
            let plan = frame_plan(&request.project, time, size, false, true)?;
            let pixels = pictures.inputs(&plan)?;
            encoder.drain(false)?;
            renderer.encode(&plan, &pixels, pts)?;
        } else if let Some(renderer) = &mut vulkan {
            let plan = frame_plan(&request.project, time, size, false, true)?;
            let pixels = renderer.argb(&plan, &pictures.inputs(&plan)?)?;
            let frame =
                frame_from_argb(size.0, size.1, &pixels).ok_or("Missing Vulkan export picture")?;
            encoder.picture(&frame, pts, video.convert_sdr)?;
        } else {
            let frame = render_frame_at(&request.project, time, size, &pictures)?;
            encoder.picture(&frame, pts, video.convert_sdr)?;
        }
        pictures.finish_frame();
    }
    let surface = gpu.is_some();
    encoder.finish(surface, time_us(rate, frames))
}
