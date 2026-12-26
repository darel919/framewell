use super::boundary::{guarded, read_string};
use super::origin::FileOrigin;
use super::sources::SOURCES;
use crate::model::Renderer;
use crate::model::{Project, Us};
use crate::render::gles::frame_plan;
use crate::render::gpu_timing::{self, FrameGpuTime};
use crate::render::renderer::effective;
use crate::render::sources::Sources;
use crate::render::{gles, vulkan};
use crate::trace;
use jni::JNIEnv;
use jni::objects::{JObject, JString};
use jni::sys::{JNI_FALSE, JNI_TRUE, jboolean, jint, jlong};
use std::cell::RefCell;

enum Surface {
    Vulkan(Box<vulkan::Renderer>, vulkan::Window),
    Gles(Box<gles::android::Renderer>),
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
                vulkan::Window::open(env, surface, size)?,
            )),
            Renderer::OpenGlEs => Ok(Self::Gles(Box::new(gles::android::Renderer::open(
                env, surface,
            )?))),
            _ => Err("No GPU renderer selected".into()),
        }
    }
}

struct Preview {
    renderer: Surface,
    project: Project,
    size: (usize, usize),
    proxies: bool,
    effects: bool,
}

impl Preview {
    fn draw(
        &mut self,
        time_us: Us,
        sources: &mut Sources,
        origin: &FileOrigin<'_, '_, '_>,
    ) -> Result<bool, String> {
        let mut plan = frame_plan(
            &self.project,
            time_us,
            self.size,
            self.proxies,
            self.effects,
        )?;
        plan.rasterize_text(|style, size, scale| origin.text(style, size, scale))?;
        let pixels = sources.pixels(origin, plan.sources())?;
        trace::cpu_copy("gpu-upload", "preview", pixels.len() * 4);
        match &mut self.renderer {
            Surface::Gles(renderer) => renderer.draw(&plan, &pixels),
            Surface::Vulkan(renderer, window) => {
                let (output, fault) = renderer.draw(&plan, &pixels)?;
                window.present(self.size, output)?;
                Ok(fault)
            }
        }
    }
}

thread_local! {
    static PREVIEW: RefCell<Option<Preview>> = const { RefCell::new(None) };
}

fn with_preview<T>(run: impl FnOnce(&mut Preview) -> Result<T, String>) -> Result<T, String> {
    PREVIEW.with_borrow_mut(|slot| run(slot.as_mut().ok_or("Preview surface is closed")?))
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
        if surface.is_null() || width <= 0 || height <= 0 {
            return Err("Invalid preview surface or size".into());
        }
        let project = read_string(env, &project)?;
        let project = serde_json::from_str(&project).map_err(|e| e.to_string())?;
        let size = (width as usize, height as usize);
        PREVIEW.set(Some(Preview {
            renderer: Surface::open(env, &surface, &project, size)?,
            project,
            size,
            proxies: proxies == JNI_TRUE,
            effects: effects == JNI_TRUE,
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
        let fault = SOURCES.with(sources, |held| {
            let origin = FileOrigin::new(&mut *env, origin);
            with_preview(|preview| preview.draw(time_us, held, &origin))
        })??;
        Ok(if fault { JNI_TRUE } else { JNI_FALSE })
    })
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
