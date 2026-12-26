use super::boundary::{guarded, new_ints, read_string};
use super::origin::FileOrigin;
use super::sources::SOURCES;
use crate::model::Renderer;
use crate::model::{Project, Us};
use crate::render::fault::{GradeStatus, Intent, Session};
use crate::render::gles::android::composition::Pictures;
use crate::render::gles::{FramePlan, frame_plan};
use crate::render::gpu_timing::{self, FrameGpuTime};
use crate::render::mastering::managed;
use crate::render::renderer::effective;
use crate::render::sources::Sources;
use crate::render::{gles, vulkan};
use crate::trace;
use jni::JNIEnv;
use jni::objects::{JObject, JString};
use jni::sys::{JNI_FALSE, JNI_TRUE, jboolean, jint, jintArray, jlong, jstring};
use std::cell::RefCell;
use std::collections::BTreeSet;

enum Surface {
    Vulkan(Box<vulkan::Renderer>, Option<vulkan::Window>),
    Gles(Box<gles::android::Renderer>, bool),
}

impl Surface {
    fn open(
        env: &JNIEnv,
        surface: &JObject,
        project: &Project,
        size: (usize, usize),
    ) -> Result<Self, String> {
        match effective(project.renderer).renderer {
            Renderer::Vulkan => Ok(Self::Vulkan(
                Box::new(vulkan::Renderer::open(size, false)?),
                (!surface.is_null())
                    .then(|| vulkan::Window::open(env, surface, size))
                    .transpose()?,
            )),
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

    fn resize(&mut self, size: (usize, usize)) -> Result<(), String> {
        match self {
            Self::Vulkan(renderer, window) => {
                renderer.resize(size)?;
                window.as_ref().map_or(Ok(()), |window| window.resize(size))
            }
            Self::Gles(..) => Ok(()),
        }
    }
}

struct Preview {
    renderer: Surface,
    project: Project,
    size: (usize, usize),
    proxies: bool,
    effects: bool,
    session: Session,
    grade_unavailable: Vec<String>,
}

impl Preview {
    fn retune(&mut self, size: (usize, usize), proxies: bool, effects: bool) -> Result<(), String> {
        if size != self.size {
            self.renderer.resize(size)?;
            self.size = size;
        }
        self.proxies = proxies;
        self.effects = effects;
        Ok(())
    }

    fn draw(
        &mut self,
        time_us: Us,
        sources: &mut Sources,
        origin: &FileOrigin<'_, '_, '_>,
        capture: bool,
    ) -> Result<(bool, Option<Vec<i32>>), String> {
        let mut plan = frame_plan(
            &self.project,
            time_us,
            self.size,
            self.proxies,
            self.effects,
        )?;
        plan.rasterize_text(|style, size, scale| origin.text(style, size, scale))?;
        let decoded;
        let argb;
        let pixels = if managed(&self.project) {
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
        self.grade_unavailable.clear();
        let drawn = match &mut self.renderer {
            Surface::Gles(renderer, local) if capture => {
                renderer.draw_program(&plan, pixels, *local, &mut self.session)
            }
            Surface::Gles(renderer, _) => renderer
                .draw(&plan, pixels, &mut self.session)
                .map(|fault| (fault, None)),
            Surface::Vulkan(renderer, window) => {
                let (output, fault) = renderer.draw(&plan, pixels, &mut self.session)?;
                if let Some(window) = window {
                    window.present(self.size, output)?;
                }
                let frame = capture.then(|| {
                    output
                        .iter()
                        .map(|&pixel| {
                            let [r, g, b, a] = pixel.to_le_bytes();
                            i32::from_le_bytes([b, g, r, a])
                        })
                        .collect()
                });
                Ok((fault, frame))
            }
        };
        self.grade_unavailable = unavailable_clips(&plan, &self.session);
        drawn
    }
}

fn unavailable_clips(plan: &FramePlan, session: &Session) -> Vec<String> {
    plan.layers
        .iter()
        .filter(|layer| session.grade_status(&layer.clip.id) == GradeStatus::Unavailable)
        .map(|layer| layer.clip.id.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

thread_local! {
    static PREVIEW: RefCell<Option<Preview>> = const { RefCell::new(None) };
}

fn with_preview<T>(run: impl FnOnce(&mut Preview) -> Result<T, String>) -> Result<T, String> {
    PREVIEW.with_borrow_mut(|slot| run(slot.as_mut().ok_or("Preview surface is closed")?))
}

fn preview_size(width: jint, height: jint) -> Result<(usize, usize), String> {
    if width <= 0 || height <= 0 {
        return Err("Invalid preview size".into());
    }
    Ok((width as usize, height as usize))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_openGlSurface(
    mut env: JNIEnv,
    _this: JObject,
    surface: JObject,
    project: JString,
    width: jint,
    height: jint,
    proxies: jboolean,
    effects: jboolean,
) {
    guarded(&mut env, (), |env| {
        PREVIEW.set(None);
        gpu_timing::clear();
        let size = preview_size(width, height)?;
        let project = read_string(env, &project)?;
        let project = serde_json::from_str(&project).map_err(|e| e.to_string())?;
        PREVIEW.set(Some(Preview {
            renderer: Surface::open(env, &surface, &project, size)?,
            project,
            size,
            proxies: proxies == JNI_TRUE,
            effects: effects == JNI_TRUE,
            session: Session::new(Intent::Interactive),
            grade_unavailable: Vec::new(),
        }));
        Ok(())
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_drawOpenGl(
    mut env: JNIEnv,
    _this: JObject,
    time_us: jlong,
    sources: jlong,
    origin: JObject,
) -> jboolean {
    guarded(&mut env, JNI_FALSE, |env| {
        let (fault, _) = draw_frame(env, time_us, sources, origin, false)?;
        Ok(if fault { JNI_TRUE } else { JNI_FALSE })
    })
}

fn draw_frame(
    env: &mut JNIEnv,
    time_us: jlong,
    sources: jlong,
    origin: JObject,
    capture: bool,
) -> Result<(bool, Option<Vec<i32>>), String> {
    SOURCES.with(sources, |held| {
        let origin = FileOrigin::new(&mut *env, origin);
        with_preview(|preview| preview.draw(time_us, held, &origin, capture))
    })?
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_drawGpu(
    mut env: JNIEnv,
    _this: JObject,
    time_us: jlong,
    sources: jlong,
    origin: JObject,
) -> jintArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let (width, height) = with_preview(|preview| Ok(preview.size))?;
        let (fault, pixels) = draw_frame(env, time_us, sources, origin, true)?;
        let mut frame = vec![i32::from(fault), width as i32, height as i32];
        if let Some(pixels) = pixels.filter(|_| !fault) {
            frame
                .try_reserve_exact(pixels.len())
                .map_err(|error| error.to_string())?;
            frame.extend(pixels);
        }
        new_ints(env, &frame)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_updateOpenGl(
    mut env: JNIEnv,
    _this: JObject,
    width: jint,
    height: jint,
    proxies: jboolean,
    effects: jboolean,
) {
    guarded(&mut env, (), |_| {
        let size = preview_size(width, height)?;
        with_preview(|preview| preview.retune(size, proxies == JNI_TRUE, effects == JNI_TRUE))
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_closeOpenGl(
    mut env: JNIEnv,
    _this: JObject,
) {
    guarded(&mut env, (), |_| {
        PREVIEW.set(None);
        gpu_timing::publish(FrameGpuTime::Unavailable(gpu_timing::NO_NATIVE_RENDERER));
        Ok(())
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_gradeUnavailable(
    mut env: JNIEnv,
    _this: JObject,
) -> jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let clips = PREVIEW.with_borrow(|slot| {
            slot.as_ref()
                .map_or_else(Vec::new, |preview| preview.grade_unavailable.clone())
        });
        let json = serde_json::to_string(&clips).map_err(|e| e.to_string())?;
        env.new_string(json)
            .map(JString::into_raw)
            .map_err(|e| e.to_string())
    })
}
