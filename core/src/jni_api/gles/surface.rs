use super::hardware::Hardware;
use crate::model::{Project, Renderer};
use crate::monitor::HdrTransfer;
use crate::render::fault::Session;
use crate::render::gles::FramePlan;
use crate::render::gles::android::composition::Pictures;
use crate::render::gles::android::monitor::monotonic_us;
use crate::render::mastering::managed;
use crate::render::renderer::effective;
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
    },
    Gles(Box<gles::android::Renderer>, bool),
}

impl Surface {
    pub fn open(
        env: &JNIEnv,
        surface: &JObject,
        project: &Project,
        size: (usize, usize),
    ) -> Result<Self, String> {
        match effective(project.renderer).renderer {
            Renderer::Vulkan => Ok(Self::Vulkan {
                renderer: Some(Box::new(vulkan::Renderer::open_preview(
                    size,
                    project.renderer == Renderer::Vulkan && managed(project),
                )?)),
                window: (!surface.is_null())
                    .then(|| vulkan::Window::open(env, surface, size))
                    .transpose()?,
                hardware: Hardware::default(),
            }),
            Renderer::OpenGlEs => {
                let local = !surface.is_null();
                let renderer = if local {
                    gles::android::Renderer::open(env, surface)?
                } else {
                    gles::android::Renderer::external_preview()?
                };
                Ok(Self::Gles(Box::new(renderer), local))
            }
            _ => Err("No GPU renderer selected".into()),
        }
    }

    pub fn resize(&mut self, size: (usize, usize)) -> Result<(), String> {
        match self {
            Self::Vulkan {
                renderer, window, ..
            } => {
                renderer
                    .as_deref_mut()
                    .ok_or("Vulkan preview is closed")?
                    .resize(size)?;
                window.as_ref().map_or(Ok(()), |window| window.resize(size))
            }
            Self::Gles(..) => Ok(()),
        }
    }
}

pub(super) type DrawnFrame = (bool, Option<Vec<i32>>, u64);

impl Surface {
    pub fn draw(
        &mut self,
        plan: &FramePlan,
        sources: &mut Sources,
        origin: &dyn Origin,
        capture: Option<i32>,
        session: &mut Session,
        project: &Project,
    ) -> Result<DrawnFrame, String> {
        let managed = managed(project);
        if let Self::Vulkan {
            renderer,
            window,
            hardware,
        } = self
        {
            let transfer = capture.and_then(HdrTransfer::from_request);
            if let Some(fault) =
                hardware.draw(renderer, plan, origin, session, transfer, managed)?
            {
                sources.release();
                let (output, packed) = renderer
                    .as_deref_mut()
                    .ok_or("Vulkan preview is closed")?
                    .surface_output(transfer);
                return present(plan, window.as_ref(), capture, output, packed, fault);
            }
        }
        let decoded;
        let argb;
        let pixels = if managed {
            decoded = sources.frames(origin, plan.sources())?;
            let bytes = decoded
                .iter()
                .map(|frame| frame.width() * frame.height() * 16)
                .sum();
            trace::cpu_copy("gpu-upload", "preview-rgba32f", bytes);
            Pictures::Decoded(&decoded)
        } else {
            argb = sources.pixels(origin, plan.sources())?;
            trace::cpu_copy("gpu-upload", "preview-rgba8", argb.len() * 4);
            Pictures::Argb(&argb)
        };
        self.draw_copy(plan, pixels, capture, session)
    }

    fn draw_copy(
        &mut self,
        plan: &FramePlan,
        pixels: Pictures<'_>,
        capture: Option<i32>,
        session: &mut Session,
    ) -> Result<DrawnFrame, String> {
        match self {
            Self::Gles(renderer, local) => match capture {
                Some(request) => renderer.draw_program(
                    plan,
                    pixels,
                    *local,
                    HdrTransfer::from_request(request),
                    session,
                ),
                None => renderer
                    .draw(plan, pixels, session)
                    .map(|fault| (fault, None, 0)),
            },
            Self::Vulkan {
                renderer, window, ..
            } => {
                let active = renderer.as_deref_mut().ok_or("Vulkan preview is closed")?;
                let (output, packed, fault) = match capture.and_then(HdrTransfer::from_request) {
                    Some(transfer) => {
                        let (output, packed, fault) =
                            active.draw_hdr(plan, pixels, session, transfer)?;
                        (output, Some(packed), fault)
                    }
                    None => {
                        let (output, fault) = active.draw(plan, pixels, session)?;
                        (output, None, fault)
                    }
                };
                present(plan, window.as_ref(), capture, output, packed, fault)
            }
        }
    }
}

fn present(
    plan: &FramePlan,
    window: Option<&vulkan::Window>,
    capture: Option<i32>,
    output: &[u32],
    packed: Option<&[u32]>,
    fault: bool,
) -> Result<DrawnFrame, String> {
    let local_us = if let Some(window) = window {
        trace::cpu_copy(
            "gpu-present",
            "vulkan-window-rgba8",
            std::mem::size_of_val(output),
        );
        window.present((plan.output.width, plan.output.height), output)?;
        monotonic_us()
    } else {
        0
    };
    let frame = match (capture, packed) {
        (_, Some(words)) => Some(words.iter().map(|&word| word as i32).collect()),
        (Some(0), None) => Some(
            output
                .iter()
                .map(|&pixel| {
                    let [r, g, b, a] = pixel.to_le_bytes();
                    i32::from_le_bytes([b, g, r, a])
                })
                .collect(),
        ),
        _ => None,
    };
    Ok((fault, frame, local_us))
}
