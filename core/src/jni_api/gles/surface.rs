use super::hardware::Hardware;
use crate::model::{Project, Renderer};
use crate::monitor::HdrTransfer;
use crate::render::fault::Session;
use crate::render::gles::FramePlan;
use crate::render::gles::android::composition::Pictures;
use crate::render::gles::android::monitor::monotonic_us;
use crate::render::gles::android::shared::Upload;
use crate::render::hdr_display::local_hdr_transfer;
use crate::render::renderer::for_project;
use crate::render::sources::{Origin, Sources};
use crate::render::{gles, vulkan};
use crate::trace;
use jni::JNIEnv;
use jni::objects::JObject;

pub(super) enum Surface {
    Vulkan {
        renderer: Option<Box<vulkan::Renderer>>,
        window: Option<vulkan::Window>,
        hardware: Hardware,
        upload: Option<Upload>,
        copy_warning: bool,
    },
    Gles(Box<gles::android::Renderer>, bool),
}

impl Surface {
    pub fn open(
        env: &JNIEnv,
        surface: &JObject,
        project: &Project,
        size: (usize, usize),
        zero_copy: bool,
        hdr: bool,
    ) -> Result<Self, String> {
        let transfer = (hdr && !surface.is_null())
            .then(|| local_hdr_transfer(project))
            .flatten();
        match for_project(project.renderer, project).renderer {
            Renderer::Vulkan => Self::open_vulkan(env, surface, project, size, zero_copy, transfer),
            Renderer::OpenGlEs => {
                let local = !surface.is_null();
                let renderer = if local {
                    gles::android::Renderer::open(env, surface, transfer)?
                } else {
                    gles::android::Renderer::external_preview()?
                };
                Ok(Self::Gles(Box::new(renderer), local))
            }
            _ => Err("preview.noGpuRenderer".into()),
        }
    }

    fn open_vulkan(
        env: &JNIEnv,
        surface: &JObject,
        project: &Project,
        size: (usize, usize),
        zero_copy: bool,
        hdr: Option<HdrTransfer>,
    ) -> Result<Self, String> {
        let decode = zero_copy && project.renderer == Renderer::Vulkan;
        let window = (!surface.is_null())
            .then(|| vulkan::Window::open(env, surface))
            .transpose()?;
        let mut copy_warning = false;
        let direct = window
            .as_ref()
            .filter(|_| zero_copy || hdr.is_some())
            .and_then(
                |window| match vulkan::Renderer::open_window(size, decode, window, hdr) {
                    Ok(renderer) => Some(renderer),
                    Err(reason) => {
                        trace::present_fallback(&reason);
                        copy_warning = true;
                        None
                    }
                },
            );
        let renderer = match direct {
            Some(renderer) => renderer,
            None => {
                if let Some(window) = &window {
                    window.resize(size)?;
                }
                vulkan::Renderer::open_preview(size, decode)?
            }
        };
        copy_warning |= decode && !renderer.can_import_decoder();
        Ok(Self::Vulkan {
            renderer: Some(Box::new(renderer)),
            window,
            hardware: Hardware::default(),
            upload: None,
            copy_warning,
        })
    }

    pub fn take_copy_warning(&mut self) -> bool {
        match self {
            Self::Vulkan { copy_warning, .. } => std::mem::take(copy_warning),
            Self::Gles(..) => false,
        }
    }

    pub fn hdr_presented(&self) -> bool {
        match self {
            Self::Vulkan { renderer, .. } => renderer
                .as_deref()
                .is_some_and(vulkan::Renderer::hdr_presented),
            Self::Gles(renderer, _) => renderer.hdr_presented(),
        }
    }

    pub fn resize(&mut self, size: (usize, usize)) -> Result<(), String> {
        match self {
            Self::Vulkan {
                renderer,
                window,
                copy_warning,
                ..
            } => {
                let active = renderer.as_deref_mut().ok_or("preview.closed")?;
                active.resize(size)?;
                let Some(window) = window else {
                    return Ok(());
                };
                if active.presenting() {
                    let hdr = active.presentation_hdr();
                    match active.start_presentation(window, hdr) {
                        Ok(()) => return Ok(()),
                        Err(reason) => {
                            trace::present_fallback(&reason);
                            *copy_warning = true;
                        }
                    }
                }
                window.resize(size)
            }
            Self::Gles(..) => Ok(()),
        }
    }
}

pub(super) type DrawnFrame = (bool, Option<u64>, u64);

impl Surface {
    pub fn draw(
        &mut self,
        plan: &FramePlan,
        sources: &mut Sources,
        origin: &dyn Origin,
        capture: bool,
        session: &mut Session,
    ) -> Result<DrawnFrame, String> {
        if let Self::Vulkan {
            renderer,
            window,
            hardware,
            upload,
            copy_warning,
        } = self
        {
            if !capture {
                *upload = None;
            }
            let transfer = renderer
                .as_deref()
                .and_then(vulkan::Renderer::presentation_hdr);
            let result = match hardware.draw(renderer, plan, origin, session, transfer) {
                Ok(result) => result,
                Err(reason) if reason.starts_with("renderer.busy:") => {
                    return Ok((false, None, 0));
                }
                Err(reason) => return Err(reason),
            };
            *copy_warning |= hardware.take_copy_warning();
            if let Some(fault) = result {
                sources.release();
                let active = renderer.as_deref_mut().ok_or("preview.closed")?;
                return present(
                    active,
                    plan,
                    window.as_ref(),
                    fault,
                    copy_warning,
                    capture.then_some(upload),
                );
            }
        }
        let decoded = sources.frames(origin, plan.sources())?;
        let bytes = decoded
            .iter()
            .map(|frame| frame.width() * frame.height() * 16)
            .sum();
        trace::cpu_copy("gpu-upload", "preview-rgba32f", bytes);
        let pixels = Pictures::Decoded(&decoded);
        self.draw_copy(plan, pixels, capture, session)
    }

    fn draw_copy(
        &mut self,
        plan: &FramePlan,
        pixels: Pictures<'_>,
        capture: bool,
        session: &mut Session,
    ) -> Result<DrawnFrame, String> {
        match self {
            Self::Gles(renderer, local) => match capture {
                true => renderer.draw_program(plan, pixels, *local, session),
                false => renderer
                    .draw(plan, pixels, session)
                    .map(|fault| (fault, None, 0)),
            },
            Self::Vulkan {
                renderer,
                window,
                copy_warning,
                upload,
                ..
            } => {
                let active = renderer.as_deref_mut().ok_or("preview.closed")?;
                let transfer = active.presentation_hdr();
                let fault = match active.draw_preview(plan, pixels, session, transfer) {
                    Ok(fault) => fault,
                    Err(reason) if reason.starts_with("renderer.busy:") => {
                        return Ok((false, None, 0));
                    }
                    Err(reason) => return Err(reason),
                };
                present(
                    active,
                    plan,
                    window.as_ref(),
                    fault,
                    copy_warning,
                    capture.then_some(upload),
                )
            }
        }
    }
}

fn present(
    active: &mut vulkan::Renderer,
    plan: &FramePlan,
    window: Option<&vulkan::Window>,
    fault: bool,
    copy_warning: &mut bool,
    upload: Option<&mut Option<Upload>>,
) -> Result<DrawnFrame, String> {
    let local_us = match window {
        Some(window) => present_window(
            active,
            window,
            (plan.output.width, plan.output.height),
            copy_warning,
        )?,
        None => 0,
    };
    let token = if fault {
        None
    } else if let Some(upload) = upload {
        publish_program(active, plan, upload, copy_warning).unwrap_or_else(|reason| {
            trace::present_fallback(&reason);
            None
        })
    } else {
        None
    };
    Ok((fault, token, local_us))
}

fn publish_program(
    active: &mut vulkan::Renderer,
    plan: &FramePlan,
    upload: &mut Option<Upload>,
    copy_warning: &mut bool,
) -> Result<Option<u64>, String> {
    if upload.is_none() {
        *upload = Some(Upload::new()?);
    }
    let upload = upload.as_mut().ok_or("preview.programUnavailable")?;
    let size = (plan.output.width, plan.output.height);
    if upload.gpu_available() {
        match upload.publish_vulkan(active, size, plan.output.domain) {
            Ok(token) => return Ok(token),
            Err(reason) if reason.starts_with("renderer.busy:") => return Ok(None),
            Err(reason) => {
                trace::present_fallback(&reason);
                *copy_warning = true;
            }
        }
    }
    let words = active.program_words()?;
    trace::cpu_copy(
        "gpu-present",
        "vulkan-program-rgba32f",
        std::mem::size_of_val(words),
    );
    upload
        .publish(size, plan.output.domain, words)
        .map(|token| Some(token.unwrap_or(0)))
}

fn present_window(
    active: &mut vulkan::Renderer,
    window: &vulkan::Window,
    size: (usize, usize),
    copy_warning: &mut bool,
) -> Result<u64, String> {
    if active.presenting() {
        match active.present(window) {
            Ok(()) => return Ok(monotonic_us()),
            Err(reason)
                if reason.starts_with("renderer.busy:")
                    && reason != "renderer.busy: Vulkan window geometry changed" =>
            {
                return Ok(0);
            }
            Err(reason) => {
                if let Err(retirement) = active.stop_presentation() {
                    if active.presenting() {
                        if !retirement.starts_with("renderer.busy:") {
                            trace::present_fallback(&retirement);
                        }
                        return Ok(0);
                    }
                    trace::present_fallback(&retirement);
                }
                trace::present_fallback(&reason);
                *copy_warning = true;
                window.resize(size)?;
            }
        }
    }
    let (output, _) = match active.surface_output(None) {
        Ok(output) => output,
        Err(reason) if reason.starts_with("renderer.busy:") => return Ok(0),
        Err(reason) => return Err(reason),
    };
    trace::cpu_copy(
        "gpu-present",
        "vulkan-window-rgba8",
        std::mem::size_of_val(output),
    );
    window.present(size, output)?;
    Ok(monotonic_us())
}
